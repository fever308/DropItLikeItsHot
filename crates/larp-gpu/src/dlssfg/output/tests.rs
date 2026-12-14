use super::*;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter, IDXGIFactory4,
};

#[test]
fn only_enabled_native_multi_frame_paths_get_a_separate_swap_chain_queue() {
    assert!(!eligible(false, true, 5, false));
    assert!(!eligible(true, false, 5, false));
    assert!(!eligible(true, true, 5, true));
    assert!(!eligible(true, true, 3, false));
    for offered in [4, 5] {
        assert!(eligible(true, true, offered, false));
    }
}

#[test]
fn a_missing_signal_cannot_be_used_as_a_dependency() {
    use windows::Win32::Foundation::E_FAIL;
    let mut timeline = Timeline::default();
    let mut queue = Vec::new();
    assert!(timeline.issue(|_| Err(E_FAIL.into())).is_err());
    assert_eq!(timeline.done, 0);
    assert!(timeline.settle(|_| Err(E_FAIL.into())).is_err());
    timeline
        .settle(|v| {
            queue.push(v);
            Ok(())
        })
        .unwrap();
    timeline
        .issue(|v| {
            queue.push(v);
            Ok(())
        })
        .unwrap();
    assert_eq!(queue, [1, 2]);
    assert_eq!(timeline.done, 2);
}

fn warp() -> windows::core::Result<ID3D12Device> {
    // SAFETY: software adapter and local D3D12 device only.
    unsafe {
        let dxgi: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
        let adapter: IDXGIAdapter = dxgi.EnumWarpAdapter()?;
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
        Ok(device.unwrap())
    }
}

/// Opt in explicitly on a hardware adapter. There is no HWND, compositor
/// binding, game process, title resource, external input or swap-chain proxy.
#[test]
#[ignore = "requires a hardware DXGI adapter"]
fn offscreen_swap_chain_handoff_and_resize() -> Result<()> {
    use windows::Win32::Graphics::Dxgi::Common::*;
    use windows::Win32::Graphics::Dxgi::*;
    // SAFETY: private device, output queue and composition chain. Every list
    // and every back buffer completes before a resize or adapter teardown.
    unsafe {
        let dxgi: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
        let adapter = dxgi.EnumAdapters1(0)?;
        let desc = adapter.GetDesc1()?;
        let end = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        println!(
            "D3D12 adapter {}",
            String::from_utf16_lossy(&desc.Description[..end])
        );
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
        let device = device.unwrap();
        let graphics: ID3D12CommandQueue =
            device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())?;
        let mut output = Output::new(&device, &graphics)?;
        let ready: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let chain: IDXGISwapChain3 = dxgi
            .CreateSwapChainForComposition(
                &output.queue,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: 128,
                    Height: 96,
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 7,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    Scaling: DXGI_SCALING_STRETCH,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    ..Default::default()
                },
                None,
            )?
            .cast()?;
        let mut n = 0;
        for (width, height, format) in [
            (128, 96, DXGI_FORMAT_R8G8B8A8_UNORM),
            (3840, 2160, DXGI_FORMAT_R10G10B10A2_UNORM),
            (192, 108, DXGI_FORMAT_R16G16B16A16_FLOAT),
        ] {
            chain.ResizeBuffers(0, width, height, format, DXGI_SWAP_CHAIN_FLAG(0))?;
            let mut last = None;
            for i in 0..38 {
                let idx = chain.GetCurrentBackBufferIndex();
                assert_ne!(last, Some(idx));
                last = Some(idx);
                let buffer: ID3D12Resource = chain.GetBuffer(idx)?;
                let stage = output.stage(&buffer)?;
                assert_eq!(stage.GetDesc().Width, u64::from(width));
                if i == 0 || i == 37 {
                    output.blit(&stage, &buffer)?;
                } else {
                    let slot = (i - 1) / 6 % SETS;
                    output.before_write(slot)?;
                    n += 1;
                    graphics.Signal(&ready, n)?;
                    output.submit(&ready, n, slot, |list| {
                        list.ResourceBarrier(&[
                            transition(
                                &buffer,
                                D3D12_RESOURCE_STATE_PRESENT,
                                D3D12_RESOURCE_STATE_COPY_DEST,
                            ),
                            transition(
                                &stage,
                                D3D12_RESOURCE_STATE_PRESENT,
                                D3D12_RESOURCE_STATE_COPY_SOURCE,
                            ),
                        ]);
                        list.CopyResource(&buffer, &stage);
                        list.ResourceBarrier(&[
                            transition(
                                &buffer,
                                D3D12_RESOURCE_STATE_COPY_DEST,
                                D3D12_RESOURCE_STATE_PRESENT,
                            ),
                            transition(
                                &stage,
                                D3D12_RESOURCE_STATE_COPY_SOURCE,
                                D3D12_RESOURCE_STATE_PRESENT,
                            ),
                        ]);
                        stage.clone()
                    })?;
                }
                chain.Present(0, DXGI_PRESENT(0)).ok()?;
            }
            assert!(output.drain(Duration::from_secs(2)));
            device.GetDeviceRemovedReason()?;
            if width == 3840 {
                timed_submissions(&chain, &mut output)?;
                device.GetDeviceRemovedReason()?;
            }
            println!(
                "{}x{} format={} 36 scheduled copies + 2 plain copies, drained",
                width, height, format.0
            );
        }
        assert_eq!(n, 108);
        Ok(())
    }
}

/// Drive the production scheduler, fences, copy queue and DXGI in real time.
/// Delay the producer signal by 24 ms while CPU frames arrive every 34.3 ms.
/// No NGX evaluation or visible window. Timing is reported rather than assumed.
fn timed_submissions(
    chain: &windows::Win32::Graphics::Dxgi::IDXGISwapChain3,
    output: &mut Output,
) -> Result<()> {
    use crate::dlssfg::{
        Shown,
        cadence::{Schedule, Tick},
    };
    use windows::Win32::Graphics::Dxgi::DXGI_PRESENT;
    const BATCHES: u32 = 90;
    let period = Duration::from_micros(34250);
    let lag = Duration::from_millis(24);
    let mut schedule = Schedule::default();
    // SAFETY: this chain belongs to output. Its staging texture is read only
    // by the output queue throughout this phase and outlives the final drain.
    unsafe {
        let first: ID3D12Resource = chain.GetBuffer(chain.GetCurrentBackBufferIndex())?;
        let src = output.stage(&first)?;
        drop(first);
        let ready: ID3D12Fence = output.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let (mut issued, mut finished, mut originals, mut lost) = (0u32, 0u32, 0u32, 0u64);
        let mut stamps = Vec::new();
        let t = Instant::now();
        while originals < BATCHES {
            let now = Instant::now();
            assert!(now - t < Duration::from_secs(10), "timed out");
            if issued < BATCHES && now >= t + period * issued && !schedule.full() {
                output.before_write(schedule.slot())?;
                issued += 1;
                schedule.push(u64::from(issued), 5, period);
            }
            if finished < issued && now >= t + period * finished + lag {
                finished += 1;
                output.graphics.Signal(&ready, u64::from(finished))?;
            }
            let done = ready.GetCompletedValue();
            let wait = match schedule.tick(done, now) {
                Tick::Show(pic) => {
                    assert!(pic.fence <= done);
                    let buffer: ID3D12Resource =
                        chain.GetBuffer(chain.GetCurrentBackBufferIndex())?;
                    output.submit(&ready, pic.fence, pic.slot, |list| {
                        let rest = D3D12_RESOURCE_STATE_PRESENT;
                        let read = D3D12_RESOURCE_STATE_COPY_SOURCE;
                        let write = D3D12_RESOURCE_STATE_COPY_DEST;
                        list.ResourceBarrier(&[
                            transition(&buffer, rest, write),
                            transition(&src, rest, read),
                        ]);
                        list.CopyResource(&buffer, &src);
                        list.ResourceBarrier(&[
                            transition(&buffer, write, rest),
                            transition(&src, read, rest),
                        ]);
                        src.clone()
                    })?;
                    let result = chain.Present(0, DXGI_PRESENT(0));
                    result.ok()?;
                    assert_eq!(result.0, 0);
                    let submitted = Instant::now();
                    stamps.push(submitted);
                    lost += pic.skipped;
                    if pic.shown == Shown::Kept {
                        originals += 1;
                        assert_eq!(pic.fence, u64::from(originals));
                    }
                    schedule.sent(submitted, pic, true, false);
                    continue;
                }
                Tick::At(at) => at,
                Tick::Idle | Tick::Fence => now + Duration::from_micros(350),
            };
            let cpu = if issued < BATCHES && !schedule.full() {
                t + period * issued
            } else {
                wait
            };
            let gpu = if finished < issued {
                t + period * finished + lag
            } else {
                wait
            };
            crate::perf_flags::wait_until(wait.min(cpu).min(gpu));
        }
        assert!(schedule.is_empty());
        assert!(output.drain(Duration::from_secs(2)));
        assert!(stamps[0] >= t + lag);
        assert_eq!(stamps.len() as u64 + lost, u64::from(BATCHES) * 6);
        let mut gaps: Vec<_> = stamps
            .windows(2)
            .map(|w| (w[1] - w[0]).as_micros())
            .collect();
        gaps.sort_unstable();
        println!(
            "4K simulated producer: originals={originals} accepted={} skipped={lost} sub_ms={} gap_us p50={} p95={} p99={} max={}",
            stamps.len(),
            gaps.iter().filter(|&&v| v < 1000).count(),
            gaps[gaps.len() / 2],
            gaps[gaps.len() * 95 / 100],
            gaps[gaps.len() * 99 / 100],
            gaps.last().unwrap()
        );
        Ok(())
    }
}

#[test]
fn display_waits_for_generation_and_graphics_cannot_reuse_a_busy_set() -> windows::core::Result<()>
{
    let device = warp()?;
    // SAFETY: private WARP queues and fences, with a CPU-controlled dependency.
    unsafe {
        let graphics: ID3D12CommandQueue =
            device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())?;
        let mut output = Output::new(&device, &graphics)?;
        let gate: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let finished: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let picture = Arc::new(1234);
        output.submit(&gate, 1, 1, |_| picture.clone())?;
        output.before_write(1)?;
        graphics.Signal(&finished, 1)?;
        let early = output.drain(Duration::from_millis(5));
        let reused = finished.GetCompletedValue();
        let retained = Arc::strong_count(&picture);
        gate.Signal(1)?;
        assert!(!early);
        assert_eq!(reused, 0);
        assert_eq!(retained, 2);
        assert!(output.drain(Duration::from_secs(2)));
        let until = Instant::now() + Duration::from_secs(2);
        while finished.GetCompletedValue() < 1 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(finished.GetCompletedValue(), 1);
        assert_eq!(Arc::strong_count(&picture), 1);
        Ok(())
    }
}

#[test]
fn completed_picture_sets_are_freed_when_the_display_pool_contracts() -> Result<()> {
    let device = warp()?;
    // SAFETY: force three lists in flight, then allow them all to complete.
    unsafe {
        let graphics: ID3D12CommandQueue =
            device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())?;
        let mut output = Output::new(&device, &graphics)?;
        let gate: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let picture = Arc::new(1234);
        for slot in 0..SETS {
            output.submit(&gate, 1, slot, |_| picture.clone())?;
        }
        gate.Signal(1)?;
        let until = Instant::now() + Duration::from_secs(2);
        while output.copied.GetCompletedValue() < SETS as u64 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(output.copied.GetCompletedValue(), SETS as u64);
        output.submit(&gate, 1, PLAIN, |_| ())?;
        let remaining = Arc::strong_count(&picture);
        assert!(output.drain(Duration::from_secs(2)));
        assert_eq!(remaining, 1);
        Ok(())
    }
}
