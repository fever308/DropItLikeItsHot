//! The host's presenting ([`Host::present`] and the swap chain it makes, [`title_window`]),
//! a child module of `host`, split out of it to keep that file under the asset policy's size
//! limit.

#![allow(clippy::wildcard_imports)]

use super::*;
use crate::dlssfg::output;

impl Presenter {
    /// Keep the swap chain and all its resources if either queue is still busy.
    fn idle_for_resize(&self) -> bool {
        settle_now(WHY_SYNC);
        if !crate::dlssfg::before_resize() {
            return false;
        }
        self.output.as_ref().is_none_or(|link| {
            link.lock().unwrap_or_else(|e| e.into_inner()).drain(std::time::Duration::from_secs(2))
        })
    }
}

impl Host {
    /// Shows `shown`, a title texture's host copy, as frame `frame` (saved
    /// if captures are on), with the planes `over` laid over it in their
    /// order (`crate::planes`), at the selected output size or, without an
    /// override, the size of the largest plane. The title has handed them to the display, which
    /// on the host is the common layout (`crate::barriers`): the copy and
    /// the draws read them there, bracketed like any of the layer's own at
    /// a submission if they are not. `None` if nothing was shown; else, in
    /// diagnostics builds, whether the frame was black.
    pub(crate) fn present(
        &self,
        shown: &crate::resource::HostTexture,
        over: &[std::sync::Arc<crate::resource::HostTexture>],
        frame: u64,
    ) -> Option<bool> {
        let _zone = larp_tracy::zone!("present: copy and Present");
        let texture = &shown.texture;
        // SAFETY: a live resource.
        let desc = unsafe { texture.GetDesc() };
        let Some(format) = swap_format(desc.Format) else {
            tracing::warn!(format = desc.Format.0, "present: a picture of this format cannot be presented");
            return None;
        };
        // The planes laid over the first, each with the format it is read
        // in: its own as the window has it.
        let over: Vec<(&crate::resource::HostTexture, DXGI_FORMAT, u32, u32)> = over
            .iter()
            .filter_map(|plane| {
                // SAFETY: a live resource.
                let of = unsafe { plane.texture.GetDesc() };
                let Some(viewed) = swap_format(of.Format) else {
                    static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                    if !ONCE.swap(true, Ordering::Relaxed) {
                        tracing::warn!(format = of.Format.0, "present: a plane of this format is not shown (said once)");
                    }
                    return None;
                };
                Some((&**plane, viewed, of.Width as u32, of.Height))
            })
            .collect();
        let own = (desc.Width as u32, desc.Height);
        // A native ultrawide output (`larp_core::NATIVE_OUTPUT`) is the window's
        // size whatever the planes' (the 4K UI plane is drawn into it); else
        // `output_mode::for_planes` (gamingwithhomie/larp 3bde1023c by yyc160).
        let (width, height) = larp_core::NATIVE_OUTPUT
            .get()
            .copied()
            .unwrap_or_else(|| crate::output_mode::for_planes(own, over.iter().map(|p| (p.2, p.3))));
        if larp_core::NATIVE_OUTPUT.get() == Some(&own) {
            static FIRST: std::sync::Once = std::sync::Once::new();
            FIRST.call_once(|| println!("resolution     title presented a {}x{} primary plane", own.0, own.1));
        }
        // The first plane is copied where it has the picture's size and no
        // exposure adjustment is active; otherwise it is drawn through `planes`.
        let whole = own == (width, height)
            && !crate::planes::exposure_active()
            && crate::planes::aspect_viewport([width, height]).is_none();
        crate::output_mode::note(own, &over.iter().map(|p| (p.2, p.3)).collect::<Vec<_>>(), (width, height), whole);
        if !over.is_empty() {
            static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !ONCE.swap(true, Ordering::Relaxed) {
                tracing::debug!(
                    first = ?own,
                    over = ?over.iter().map(|plane| (plane.2, plane.3)).collect::<Vec<_>>(),
                    picture = ?(width, height),
                    frame,
                    "present: the title presents more than one plane; the later ones are blended over the first"
                );
            }
        }
        let mut presenter = self.presenter.lock().unwrap_or_else(|e| e.into_inner());
        // The title destroyed the window the swap chain shows in (a white screen
        // from then on): a new swap chain, on the window it has now (DelusionFix
        // 1.5.0, by way of CNF's larp source of 2026-12-07).
        // SAFETY: a plain query of a handle, valid or not.
        if presenter.as_ref().is_some_and(|p| unsafe { !IsWindow(Some(p.hwnd)).as_bool() }) {
            tracing::warn!("swap chain: its window was destroyed, made again");
            if !presenter.as_ref()?.idle_for_resize() { return None; }
            // Not the window shown in any more: until a swap chain is made
            // for another, the helpers that read it find none (gamingwithhomie 95df3387d).
            SHOWN_IN.store(0, Ordering::Release);
            *presenter = None;
        }
        if presenter.is_none() {
            *presenter = match self.presenter(width, height, format) {
                Ok(p) => Some(p),
                Err(e) => {
                    tracing::warn!(error = %e, "swap chain: not made");
                    return None;
                }
            };
        }
        let p = presenter.as_mut()?;
        if (p.width, p.height, p.format) != (width, height, format) {
            // Presents sent ahead hold back buffers until they have run.
            if !p.idle_for_resize() { return None; }
            // SAFETY: no back buffer is held; every submission was waited for.
            // 0: the count it was made with. Asking the count again could change it
            // (a Skodar swap chain's 3 became 2 once F10 named another generator).
            let resized = unsafe { p.swap_chain.ResizeBuffers(0, width, height, format, swap_chain_flags()) };
            match resized {
                Ok(()) => {
                    (p.width, p.height, p.format) = (width, height, format);
                    crate::hdr::apply_swap_chain(&p.swap_chain, format);
                    tracing::info!(
                        width,
                        height,
                        format = format.0,
                        frame,
                        "swap chain: buffers made again for another size or format"
                    );
                    self.log_video_memory("right after the swap chain's buffers were made again");
                }
                Err(e) => {
                    tracing::warn!(error = %e, width, height, "swap chain: not resized");
                    return None;
                }
            }
        }
        // Frame generation shows the frame itself, behind the frames it
        // generates before it, unless the frame is read back at once.
        let read_now = crate::capture::wanted(frame) || crate::capture::listed(frame);
        let laid: Vec<crate::dlssfg::Over> = over.iter().map(|plane| (plane.0, plane.1)).collect();
        if crate::dlssfg::present(self, &p.swap_chain, p.output.as_ref(), shown, &laid, [own.0, own.1], [width, height], format, read_now) {
            p.meter.frame(p.hwnd);
            return Some(false);
        }
        // SAFETY: our swap chain, list and a live source texture.
        unsafe {
            let index = p.swap_chain.GetCurrentBackBufferIndex();
            let Ok(buffer) = p.swap_chain.GetBuffer::<ID3D12Resource>(index) else {
                return None;
            };
            // Only the queue that owns the swap chain may write its buffers.
            // All earlier generated pictures have been drained before the
            // plain path. No output lock is held while submitting to GRAPHICS.
            let back = match &p.output {
                Some(link) => link.lock().unwrap_or_else(|e| e.into_inner()).stage(&buffer)
                    .inspect_err(|e| tracing::warn!(error = %e, "FG: staging the plain frame failed")).ok()?,
                None => buffer.clone(),
            };
            // Sent ahead ([`late`]) unless the frame is to be
            // read back at once (a saved or listed frame): then a list of
            // its own, one whose last flight has finished or a new one.
            let mut air = 0;
            let slot = if late() && !read_now {
                let finished = FINISHED.load(Ordering::Acquire);
                air = p.ahead.iter().filter(|(_, flown)| *flown > finished).count() as u64;
                p.ahead.iter().position(|(_, flown)| *flown <= finished).or_else(|| {
                    let list = self.new_list().ok()?;
                    list.close();
                    p.ahead.push((list, 0));
                    Some(p.ahead.len() - 1)
                })
            } else {
                None
            };
            let copy = match slot {
                Some(i) => &p.ahead[i].0,
                None => &p.copy,
            };
            copy.reset();
            let list = &copy.list;
            // Its card time under its own name; it goes with the
            // submission made of it below (`crate::cardzones::layer`).
            crate::cardzones::layer(list, false, "layer: the present's copy");
            let reads = if whole { crate::barriers::ACCESS_COPY_SOURCE } else { crate::barriers::ACCESS_SHADER_RESOURCE };
            let (mut read, mut unread) = crate::barriers::bracket(shown, reads);
            for plane in &over {
                let (there, from) = crate::barriers::bracket(plane.0, crate::barriers::ACCESS_SHADER_RESOURCE);
                read.extend(there);
                unread.extend(from);
            }
            crate::barriers::record_textures(list, &read);
            // The picture: the first plane, then the others over it. With
            // planes drawn, a saved frame is read from the picture.
            let drawn = !whole || !over.is_empty();
            let mut state = D3D12_RESOURCE_STATE_PRESENT;
            let to = |state: &mut D3D12_RESOURCE_STATES, next: D3D12_RESOURCE_STATES| {
                if *state != next {
                    list.ResourceBarrier(&[transition(&back, *state, next)]);
                    *state = next;
                }
            };
            if whole {
                to(&mut state, D3D12_RESOURCE_STATE_COPY_DEST);
                list.CopyResource(&back, texture);
            }
            if drawn {
                to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                let size = [width, height];
                let one = (over.len() == 1).then(|| (&over[0].0.texture, over[0].1));
                if whole || !one.is_some_and(|p| crate::planes::fused(self, list, &back, size, format, (texture, format), p)) {
                    if !whole {
                        crate::planes::record(self, list, &back, size, format, texture, format, false);
                    }
                    for plane in &over {
                        crate::planes::record(self, list, &back, size, format, &plane.0.texture, plane.1, true);
                    }
                }
            }
            let capture = crate::capture::wanted(frame)
                .then(|| {
                    if drawn {
                        to(&mut state, D3D12_RESOURCE_STATE_COPY_SOURCE);
                        crate::capture::read_back(&self.device, list, &back)
                    } else {
                        crate::capture::read_back(&self.device, list, texture)
                    }
                })
                .flatten();
            // The layer's panels over the frame, if one shows (drawn: the back buffer a render target).
            let overlay = if crate::overlay::shown() {
                to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                crate::overlay::record(self, list, &back, format, width, height)
            } else {
                None
            };
            #[cfg(feature = "diagnostics")]
            let probe = if slot.is_some() { None } else { crate::capture::probe(&self.device, list, texture) };
            // Diagnostics: rows for the pass recorder's flash detector.
            #[cfg(feature = "diagnostics")]
            let rows = crate::passrec::rows(list, texture, frame);
            crate::barriers::record_textures(list, &unread);
            to(&mut state, D3D12_RESOURCE_STATE_PRESENT);
            crate::cardzones::layer_close(list);
            copy.close();
            let flown = match slot {
                Some(i) => {
                    let flown = self.execute_own(copy);
                    p.ahead[i].1 = flown;
                    flown
                }
                None => {
                    self.execute(&[copy]);
                    0
                }
            };
            #[cfg(feature = "diagnostics")]
            crate::passrec::rows_sent(rows, flown);
            if let Some(panel) = overlay {
                // Until the list that copies from it has run.
                retire_one(0, panel);
            }
            if let Some((buffer, footprint)) = capture {
                crate::capture::save_read_back(frame, &buffer, &footprint);
            }
            if let Some(link) = &p.output {
                link.lock().unwrap_or_else(|e| e.into_inner()).blit(&back, &buffer)
                    .inspect_err(|e| tracing::warn!(error = %e, "FG: plain frame copy failed")).ok()?;
            }
            {
                let _zone = larp_tracy::zone!("swap chain Present");
                let called = std::time::Instant::now();
                // The frame cap and pacing (`crate::framecap`): with Streamline's or Skodar's frame generation one present is all of a frame's pictures.
                crate::framecap::pace((crate::streamline::active() || crate::skodar::ready()) && crate::dlssfg::running().is_some(), true);
                presented(p.swap_chain.Present(0, present_flags()));
                crate::mousetrace::present();
                if flown != 0 {
                    present_ahead(flown, air, called.elapsed());
                }
                crate::skodar::presented();
            }
            p.meter.frame(p.hwnd);
            #[cfg(feature = "diagnostics")]
            return Some(probe.is_some_and(|b| crate::capture::black(&b)));
            #[cfg(not(feature = "diagnostics"))]
            Some(false)
        }
    }

    fn presenter(
        &self,
        width: u32,
        height: u32,
        format: DXGI_FORMAT,
    ) -> windows::core::Result<Presenter> {
        let hwnd = match title_window() {
            Some(hwnd) => hwnd,
            None => window(width, height)?,
        };
        self.log_video_memory("right before the swap chain is made");
        // SAFETY: plain object creation for our window.
        unsafe {
            let mut factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            // With Streamline, its proxy: the swap chain made through it is
            // Streamline's, which presents and paces DLSS-G's frames.
            if let Some(proxy) = crate::streamline::upgrade_factory(&factory) {
                factory = proxy;
            }
            // Presents that the screen's refresh does not hold, where the
            // system has them ([`TEARING`], [`variable_refresh`]).
            TEARING.store(variable_refresh(), Ordering::Relaxed);
            let mut desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width,
                Height: height,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                // Two, or more where DLSS generates 3x or 4x (`crate::dlssfg`).
                BufferCount: crate::dlssfg::swap_chain_buffers(),
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                Flags: swap_chain_flags().0 as u32,
                ..Default::default()
            };
            // Through Skodar's (Streamline's) proxies where its frame
            // generation runs: its swap chain then shows the frames it makes.
            let proxied = crate::skodar::swap_chain_factory(&factory).map(|(proxy, queue)| {
                proxy
                    .CreateSwapChainForHwnd(&queue, hwnd, &desc, None, None)
                    .and_then(|s| s.cast::<IDXGISwapChain3>())
            });
            let mut output = None;
            let swap_chain = match proxied {
                Some(Ok(swap_chain)) => {
                    crate::skodar::swap_chain_made(true, None);
                    swap_chain
                }
                made => {
                    if let Some(Err(e)) = &made {
                        crate::skodar::swap_chain_made(false, Some(e));
                    }
                    let graphics = &self.queues[crate::queues::GRAPHICS];
                    let dedicated = output::request().and_then(|buffers| {
                        let mut high = desc;
                        high.BufferCount = buffers.max(desc.BufferCount);
                        let attempt = output::Output::new(&self.device, graphics).and_then(|side| {
                            let chain = factory.CreateSwapChainForHwnd(&side.queue, hwnd, &high, None, None)?
                                .cast::<IDXGISwapChain3>()?;
                            Ok((side, chain))
                        });
                        match attempt {
                            Ok((side, chain)) => {
                                desc = high;
                                output = Some(std::sync::Arc::new(Mutex::new(side)));
                                tracing::info!(buffers = desc.BufferCount, "FG: dedicated presentation queue ready");
                                Some(chain)
                            }
                            Err(e) => {
                                tracing::warn!(error = %e, "FG: dedicated presentation unavailable, using graphics queue");
                                None
                            }
                        }
                    });
                    match dedicated {
                        Some(chain) => chain,
                        None => factory.CreateSwapChainForHwnd(graphics, hwnd, &desc, None, None)?.cast::<IDXGISwapChain3>()?,
                    }
                }
            };
            crate::hdr::apply_swap_chain(&swap_chain, format);
            // DXGI's own Alt+Enter puts the swap chain into its full-screen
            // state, where a flip-model swap chain presents nothing until
            // its buffers are made again for the screen; ours follow the
            // title's picture. The layer takes the key itself
            // ([`alt_enter`]). On the factory the swap chain names as its
            // parent, which is the one whose association counts.
            // Also on the factory it was made from: behind Streamline's
            // proxy (Skodar) the parent named may be the proxy's.
            let _ = factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER);
            let associated = swap_chain
                .GetParent::<IDXGIFactory1>()
                .and_then(|parent| parent.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER));
            if let Err(e) = associated {
                tracing::warn!(error = %e, "window: DXGI still handles Alt+Enter (its full-screen state shows nothing)");
            }
            SHOWN_IN.store(hwnd.0 as usize, Ordering::Release);
            if window_mode::start_borderless() {
                window_mode::post_borderless(hwnd);
                tracing::info!("display mode: borderless at start (LARP_DISPLAY_MODE)");
            }
            let copy = self.new_list()?;
            copy.close();
            tracing::info!(
                width,
                height,
                format = format.0,
                tearing = TEARING.load(Ordering::Relaxed),
                buffers = desc.BufferCount,
                "swap chain: presenting to a window"
            );
            self.log_video_memory("right after the swap chain is made");
            Ok(Presenter {
                swap_chain,
                output,
                width,
                height,
                format,
                copy,
                ahead: Vec::new(),
                hwnd,
                meter: Meter::new(),
            })
        }
    }
}

/// A visible top-level window of this process: the one the title made, if
/// it made one.
fn title_window() -> Option<HWND> {
    extern "system" fn visit(hwnd: HWND, found: LPARAM) -> windows::core::BOOL {
        let mut process = 0;
        // SAFETY: a window handle from the enumeration; `found` is ours.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut process));
            if process == windows::Win32::System::Threading::GetCurrentProcessId()
                && IsWindowVisible(hwnd).as_bool()
            {
                *(found.0 as *mut Option<HWND>) = Some(hwnd);
                return false.into();
            }
        }
        true.into()
    }
    let mut found: Option<HWND> = None;
    // SAFETY: the callback only writes `found`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut found as isize)) };
    found
}
