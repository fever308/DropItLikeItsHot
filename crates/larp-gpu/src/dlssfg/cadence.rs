//! Bounded presentation of native high-rate batches. The CPU can record
//! the next frame while the GPU finishes this one. Time starts at completion.
use super::Shown;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

#[path = "pacing.rs"]
mod pacing;

/// One being displayed, one rendering, one for a short CPU lead.
pub(super) const SETS: usize = 3;

pub(super) struct Picture {
    pub slot: usize,
    pub fence: u64,
    pub shown: Shown,
    pub skipped: u64,
}

pub(super) enum Tick {
    Idle,
    Fence,
    At(Instant),
    Show(Picture),
}

struct Batch {
    slot: usize,
    fence: u64,
    each: u32,
    next: u32,
    step: Duration,
    ready: Option<Instant>,
}

impl Batch {
    fn picture(&self, position: u32) -> Picture {
        Picture {
            slot: self.slot,
            fence: self.fence,
            shown: if position == self.each {
                Shown::Kept
            } else {
                Shown::Generated(position as usize)
            },
            skipped: u64::from(position - self.next),
        }
    }
}

#[derive(Default)]
pub(super) struct Schedule {
    batches: VecDeque<Batch>,
    slot: usize,
    // Start and return of the preceding presentation are different clocks.
    // Use the former for cadence and the latter only to avoid bursts.
    last: Option<Instant>,
    released: Option<Instant>,
    meter: Meter,
}

/// One sample covers whole scheduled batches only. A successful call to
/// Present is a submission, not proof that the panel scanned out the image.
#[derive(Default)]
struct Meter {
    since: Option<Instant>,
    last: Option<Instant>,
    batches: u64,
    accepted: u64,
    rejected: u64,
    late: u64,
    forced: u64,
    sub_ms: u64,
    worst_gap: Duration,
    late_slots: [u64; 6],
    last_submit: Duration,
    held_on_skip: u64,
    wake_on_skip: u64,
    relock_on_skip: u64,
    pending: [Duration; 2],
    submit_max: Duration,
}

impl Meter {
    fn record(&mut self, at: Instant, original: bool, ok: bool, skipped: u64, forced: bool) {
        let start = *self.since.get_or_insert(at);
        if forced {
            self.forced += skipped;
        } else {
            self.late += skipped;
        }
        if ok {
            self.accepted += 1;
            if let Some(last) = self.last.replace(at) {
                let gap = at.saturating_duration_since(last);
                self.worst_gap = self.worst_gap.max(gap);
                self.sub_ms += u64::from(gap < Duration::from_millis(1));
            }
        } else {
            self.rejected += 1;
        }
        if !original {
            return;
        }
        self.batches += 1;
        if at.duration_since(start) >= Duration::from_secs(10) {
            tracing::info!(
                batches = self.batches,
                accepted_each = format_args!("{:.2}", self.accepted as f64 / self.batches as f64),
                deadline_skips = self.late,
                late_slots = ?self.late_slots,
                prior_submit_late = self.held_on_skip,
                timer_late = self.wake_on_skip,
                mutex_late = self.relock_on_skip,
                max_submit_us = self.submit_max.as_micros() as u64,
                forced_skips = self.forced,
                unsuccessful = self.rejected,
                sub_ms = self.sub_ms,
                max_gap_ms = format_args!("{:.2}", self.worst_gap.as_secs_f64() * 1000.0),
                "DLSS FG pacing"
            );
            *self = Self {
                since: Some(at),
                last: self.last,
                ..Self::default()
            };
        }
    }
}

impl Schedule {
    pub fn is_empty(&self) -> bool {
        self.batches.is_empty()
    }

    pub fn full(&self) -> bool {
        self.batches.len() == SETS
    }

    pub fn slot(&self) -> usize {
        self.slot
    }

    pub fn push(&mut self, fence: u64, each: u32, interval: Duration) {
        debug_assert!(!self.full());
        let step =
            interval.clamp(Duration::from_millis(4), Duration::from_millis(100)) / (each + 1);
        self.batches.push_back(Batch {
            slot: self.slot,
            fence,
            each,
            next: 0,
            step,
            ready: None,
        });
        self.slot = (self.slot + 1) % SETS;
    }

    /// On teardown, fallback or a full ring, never drop the original.
    pub fn finish_oldest(&mut self) -> Option<Picture> {
        let batch = self.batches.pop_front()?;
        Some(batch.picture(batch.each))
    }

    pub fn on_wake(&mut self, target: Instant, woke: Instant, locked: Instant) {
        self.meter.pending = [
            woke.saturating_duration_since(target),
            locked.saturating_duration_since(woke),
        ];
    }

    pub fn sent(&mut self, at: Instant, pic: Picture, ok: bool, forced: bool) {
        if !forced && let Some(start) = self.last {
            self.meter.last_submit = at.saturating_duration_since(start);
            self.meter.submit_max = self.meter.submit_max.max(self.meter.last_submit);
        }
        if forced {
            self.last = Some(at);
        }
        self.released = Some(at);
        self.meter
            .record(at, pic.shown == Shown::Kept, ok, pic.skipped, forced);
    }

    pub fn reset_timing(&mut self) {
        self.last = None;
        self.released = None;
        self.meter = Meter::default();
    }

    pub fn tick(&mut self, completed: u64, now: Instant) -> Tick {
        // Observe even the next batch's completion during a delayed present.
        // A slow display must not accumulate a growing backlog of new batches.
        for batch in &mut self.batches {
            if batch.fence > completed {
                break;
            }
            batch.ready.get_or_insert(now);
        }
        let Some(batch) = self.batches.front_mut() else {
            return Tick::Idle;
        };
        let Some(ready) = batch.ready else {
            return Tick::Fence;
        };
        let due = ready + batch.step * batch.next;
        let end = ready + batch.step * batch.each;
        let pending = batch.each - batch.next;
        let earliest = match self.last {
            Some(last) if batch.next == 0 => due.max(last + batch.step / 2),
            Some(last) => pacing::next(last, due, end, pending + 1),
            None => due,
        };
        // Charging the work inside Present to every following interval
        // erodes the end of a batch. Only impose a short return-to-start
        // guard when a blocking Present has used up the normal spacing.
        let earliest = self.released.map_or(earliest, |finished| {
            // Keep half a slot after a late return. If even the original
            // is overdue, keep a shorter gap and let the backlog clear.
            let hold = if finished >= end {
                batch.step / 3
            } else {
                batch.step / 2
            };
            earliest.max(finished + hold.max(Duration::from_millis(1)))
        });
        if earliest > now {
            return Tick::At(earliest);
        }
        let position = batch.next + pacing::skip(now, end, batch.step, pending);
        if position == batch.each && now < end {
            // An overdue interpolated frame no longer fits. Keep the original
            // at its own deadline and account for the dropped slots only once.
            return Tick::At(end);
        }
        let pic = batch.picture(position);
        let skipped = pic.skipped;
        if skipped != 0 {
            for index in batch.next..position {
                if let Some(counter) = self.meter.late_slots.get_mut(index as usize) {
                    *counter += 1;
                }
            }
            let threshold = batch.step / 2;
            if self.meter.last_submit > threshold {
                self.meter.held_on_skip += skipped;
            }
            if self.meter.pending[0] > threshold {
                self.meter.wake_on_skip += skipped;
            }
            if self.meter.pending[1] > threshold {
                self.meter.relock_on_skip += skipped;
            }
        }
        self.meter.pending = [Duration::ZERO; 2];
        if position == batch.each {
            self.batches.pop_front();
        } else {
            batch.next = position + 1;
        }
        self.last = Some(now);
        Tick::Show(pic)
    }
}
