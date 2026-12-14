//! Re-space native DLSS pictures after a late wake. The closing real frame
//! keeps its deadline. Do not turn a missed interval into a burst of presents.
use std::time::{Duration, Instant};

/// Keep as many pending pictures as fit before the original. Aim for at
/// least two thirds of a slot, with a little tolerance for timer overshoot
/// on successive wakes. A nearly expired slot is never worth a burst.
pub(super) fn skip(now: Instant, end: Instant, step: Duration, pending: u32) -> u32 {
    if pending == 0 || now >= end || step.is_zero() {
        return pending;
    }
    let tolerance = (step / 12).min(Duration::from_micros(250));
    let minimum = Duration::from_millis(1);
    let gap = (step * 2 / 3 - tolerance).max(minimum);
    // Unlike intervening slots, a single shorter last interval cannot set
    // off a train of compressed generated frames. Give it half a step.
    let last_gap = (step / 2).max(minimum);
    let remaining = end.duration_since(now);
    if remaining < last_gap {
        return pending;
    }
    let room = 1 + (remaining - last_gap).as_nanos() / gap.as_nanos();
    u128::from(pending).saturating_sub(room) as u32
}

/// The next output stays on its nominal beat unless the last present
/// started late. Share the time left equally up to the original deadline.
pub(super) fn next(last: Instant, nominal: Instant, end: Instant, intervals: u32) -> Instant {
    if intervals <= 1 || last >= end {
        return end;
    }
    nominal
        .max(last + end.duration_since(last) / intervals)
        .min(end)
}
