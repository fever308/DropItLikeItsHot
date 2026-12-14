//! A dedicated direct queue for native high-rate DLSS. Based on the
//! presentation design of janvitos and nikitronick-crypto (larpcity/larp
//! #1232, #4297). Each swap chain owns its queue, fences and list pool.
//! Only this queue writes that swap chain's back buffers. The plain path
//! draws to a staging surface on GRAPHICS, then copies here (menus, captures,
//! a missing camera, or frame generation disabled in the menu).
use super::{Generator, cadence::SETS};
use crate::host::transition;
use std::any::Any;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{Interface, Result};

#[cfg(test)]
mod tests;

pub(crate) type Link = Arc<Mutex<Output>>;
const PLAIN: usize = SETS;

fn eligible(enabled: bool, native: bool, offered: u32, proxy: bool) -> bool {
    enabled && native && offered > super::MOST_GENERATED && !proxy
}

pub(super) fn enabled() -> bool {
    std::env::var("LARP_FG_PRESENT_QUEUE").is_ok_and(|v| v.trim() == "1")
}

pub(crate) fn request() -> Option<u32> {
    let on = enabled();
    if !on {
        return None;
    }
    let (generator, offered) = super::offered().ok()?;
    let native = generator == Generator::Dlss;
    let proxy = crate::streamline::active() || crate::skodar::reflex_ready();
    eligible(on, native, offered, proxy).then_some(super::buffers_for(offered))
}

/// A signal belongs to a list which was already sent. If it fails, keep all
/// its resources and reissue that same signal before a dependency or reuse.
#[derive(Default)]
struct Timeline {
    done: u64,
    owed: bool,
}

impl Timeline {
    fn settle(&mut self, signal: impl FnOnce(u64) -> Result<()>) -> Result<()> {
        if self.owed {
            signal(self.done + 1)?;
            self.done += 1;
            self.owed = false;
        }
        Ok(())
    }

    fn issue(&mut self, signal: impl FnOnce(u64) -> Result<()>) -> Result<()> {
        debug_assert!(!self.owed);
        self.owed = true;
        self.settle(signal)
    }
}

struct Draw {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: u64,
    retained: Option<Box<dyn Any + Send>>,
}

pub(crate) struct Output {
    device: ID3D12Device,
    pub(crate) queue: ID3D12CommandQueue,
    graphics: ID3D12CommandQueue,
    copied: ID3D12Fence,
    timeline: Timeline,
    reads: [u64; SETS + 1],
    pool: Vec<Draw>,
    plain_ready: ID3D12Fence,
    plain_sent: u64,
    staging: Option<ID3D12Resource>,
}

impl Output {
    pub(crate) fn new(device: &ID3D12Device, graphics: &ID3D12CommandQueue) -> Result<Self> {
        // SAFETY: plain D3D12 object creation on the same device as GRAPHICS.
        unsafe {
            let direct = D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                Priority: D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0,
                ..Default::default()
            };
            let queue = device.CreateCommandQueue(&direct).or_else(|_| {
                device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                    Priority: D3D12_COMMAND_QUEUE_PRIORITY_NORMAL.0,
                    ..direct
                })
            })?;
            Ok(Self {
                device: device.clone(),
                graphics: graphics.clone(),
                queue,
                copied: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                timeline: Timeline::default(),
                reads: [0; SETS + 1],
                pool: Vec::new(),
                plain_ready: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                plain_sent: 0,
                staging: None,
            })
        }
    }

    fn settle(&mut self) -> Result<()> {
        // SAFETY: the preceding list is on this queue and the fence lives with it.
        self.timeline
            .settle(|value| unsafe { self.queue.Signal(&self.copied, value) })
    }

    /// Enqueue the dependency before recording another generation into a set.
    /// A never-issued fence value must never reach a queue wait.
    pub(super) fn before_write(&mut self, slot: usize) -> Result<()> {
        self.settle()?;
        let value = self.reads[slot];
        // SAFETY: the slot's last read has a successful signal by now.
        unsafe {
            if value != 0 && self.copied.GetCompletedValue() < value {
                self.graphics.Wait(&self.copied, value)?;
            }
        }
        Ok(())
    }

    fn take_list(&mut self) -> Result<Draw> {
        // SAFETY: reuse only after completion, otherwise create an idle list.
        unsafe {
            let done = self.copied.GetCompletedValue();
            // A change of mode can shrink the number of in-flight lists.
            // The idle tail of the pool must not pin old high-resolution sets.
            for draw in &mut self.pool {
                if draw.fence <= done {
                    draw.retained = None;
                }
            }
            if let Some(i) = self.pool.iter().position(|entry| entry.fence <= done) {
                let entry = self.pool.swap_remove(i);
                entry.allocator.Reset()?;
                entry.list.Reset(&entry.allocator, None)?;
                return Ok(entry);
            }
            let allocator = self
                .device
                .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list = self.device.CreateCommandList(
                0,
                D3D12_COMMAND_LIST_TYPE_DIRECT,
                &allocator,
                None,
            )?;
            Ok(Draw {
                allocator,
                list,
                fence: 0,
                retained: None,
            })
        }
    }

    /// The caller has successfully signalled ready on GRAPHICS. The return
    /// value of record owns the inputs until the copy or draw has completed.
    pub(super) fn submit<T: Any + Send>(
        &mut self,
        ready: &ID3D12Fence,
        value: u64,
        slot: usize,
        record: impl FnOnce(&ID3D12GraphicsCommandList) -> T,
    ) -> Result<()> {
        self.settle()?;
        let mut draw = self.take_list()?;
        draw.retained = Some(Box::new(record(&draw.list)));
        draw.fence = self.timeline.done + 1;
        // SAFETY: this list belongs to this queue, the slot is ready after
        // the producer's signal. Keep the submitted list even on Signal failure.
        unsafe {
            draw.list.Close()?;
            let cmd: ID3D12CommandList = draw.list.cast()?;
            self.queue.Wait(ready, value)?;
            self.queue.ExecuteCommandLists(&[Some(cmd)]);
            self.reads[slot] = draw.fence;
            self.pool.push(draw);
            self.timeline.issue(|v| self.queue.Signal(&self.copied, v))
        }
    }

    /// Plain frames stay on the graphics queue until their last copy.
    pub(crate) fn stage(&mut self, buffer: &ID3D12Resource) -> Result<ID3D12Resource> {
        self.before_write(PLAIN)?;
        if let Some(staging) = &self.staging {
            return Ok(staging.clone());
        }
        // SAFETY: size, sample count and format follow this swap chain. On
        // resize the old staging texture is cleared only after both queues drain.
        unsafe {
            let desc = D3D12_RESOURCE_DESC {
                Alignment: 0,
                Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                ..buffer.GetDesc()
            };
            let heap = D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..Default::default()
            };
            let mut resource: Option<ID3D12Resource> = None;
            self.device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_PRESENT,
                None,
                &mut resource,
            )?;
            let made = resource
                .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
            self.staging = Some(made.clone());
            Ok(made)
        }
    }

    pub(crate) fn blit(&mut self, stage: &ID3D12Resource, buffer: &ID3D12Resource) -> Result<()> {
        let next = self.plain_sent + 1;
        // SAFETY: all producers of the plain frame have been submitted to GRAPHICS.
        unsafe {
            self.graphics.Signal(&self.plain_ready, next)?;
        }
        self.plain_sent = next;
        let ready = self.plain_ready.clone();
        self.submit(&ready, next, PLAIN, |list| {
            // SAFETY: same size and format. Only this queue accesses the
            // actual back buffer. Both resources return to their rest state.
            unsafe {
                let rest = D3D12_RESOURCE_STATE_PRESENT;
                let src = D3D12_RESOURCE_STATE_COPY_SOURCE;
                let dst = D3D12_RESOURCE_STATE_COPY_DEST;
                list.ResourceBarrier(&[
                    transition(stage, rest, src),
                    transition(buffer, rest, dst),
                ]);
                list.CopyResource(buffer, stage);
                list.ResourceBarrier(&[
                    transition(stage, src, rest),
                    transition(buffer, dst, rest),
                ]);
            }
            stage.clone()
        })
    }

    /// Before resize or window replacement, also cover the final DXGI
    /// present. Keep all references intact if a signal or bounded wait fails.
    pub(crate) fn drain(&mut self, timeout: Duration) -> bool {
        // SAFETY: exclusive access to the output and monotonically increasing values.
        unsafe {
            if self.settle().is_err()
                || self
                    .timeline
                    .issue(|v| self.queue.Signal(&self.copied, v))
                    .is_err()
            {
                return false;
            }
            let limit = Instant::now() + timeout;
            while self.copied.GetCompletedValue() < self.timeline.done {
                if Instant::now() >= limit {
                    return false;
                }
                std::thread::sleep(Duration::from_micros(200));
            }
        }
        self.pool.clear();
        self.staging = None;
        self.reads = [0; SETS + 1];
        true
    }
}
