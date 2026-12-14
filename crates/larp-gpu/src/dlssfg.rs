//! Frame generation between the title's presented frames, by one of two
//! generators: NVIDIA's DLSS frame generation, through NGX by default
//! (the same core the upscaler uses, [`crate::dlss`]; nothing of NVIDIA's
//! is linked) or through NVIDIA Streamline where `LARP_FG_BACKEND=streamline`
//! asks for it ([`crate::streamline`]), or AMD's FSR frame generation
//! ([`crate::fsrfg`]). How many frames are generated to each of
//! the title's (none, or one to five for 2x to 6x) and by which
//! generator are asked for at any time ([`ask`], [`ask_generator`], from the
//! layer's settings: at the start and from its menu), within what the
//! generator offers ([`offered`], up to five for native NGX, one for FSR). Off until
//! asked. Unless one is named, DLSS generates where NGX (or Streamline, when
//! it is the backend) offers it, else FSR where AMD's runtime does; DLSS (or
//! Skodar) named where NGX (or Streamline) says it is not there (RTX 20/30
//! without the MFG Unlocker, GTX) is that default's too ([`pick`]). The only
//! limits on the count are the hardware's: DLSS 2x on RTX 20/30 (with the
//! unlocker), 3x and 4x where NGX or Streamline say so (RTX 50, RTX 40
//! unlocked), 5x and 6x on RTX 50 where NGX offers them, FSR 2x,
//! and the safety net of [`small_card`]. Either
//! generator works with either of the layer's upscalers: both answer the
//! title's upscaler dispatch, which gives frame generation its inputs.
//!
//! They differ in who shows the frames. With Streamline, Streamline does:
//! the swap chain is its proxy, a frame's camera and inputs are given to it
//! ([`streamline_frame`]) and the title's present, made as it always is,
//! becomes the generated frames and the title's own, each shown at its time
//! by Streamline's pacing. With NGX's DLSS and with FSR the layer does: the
//! feature (NGX's, or the context AMD's runtime makes, [`crate::ffx`])
//! writes into pictures of ours, and a thread of ours shows them (below).
//! All need the same three things of each of the title's frames:
//!
//! - its depth and motion vectors, which the title names in its upscaler
//!   dispatch and may write again before its present: [`dispatched`] copies
//!   them, in the title's list where the dispatch stands, into textures of
//!   ours;
//! - its camera, read from the title's viewport record at the same point
//!   (through what `apps/larp` set with [`set_camera_source`]);
//! - its final picture, which is what the title presents: [`present`].
//!
//! The title records a frame's dispatch, submits its lists and presents on
//! different threads, and it records the next frame while this one is still
//! to be presented; so what [`dispatched`] gathers waits by title list until
//! that list is submitted ([`submitted`], on the thread that also presents).
//!
//! With NGX or FSR, at a present the frames between the last picture and
//! this one are generated on a list of ours and the first is shown at once; the others
//! and the title's own picture, kept in a texture of ours, are shown at
//! even steps of the title's frame time by a thread of ours ([`pacer`]).
//! On the dedicated output queue at native 5x and 6x, all pictures wait
//! for their generation fence. Overlapping batches use independent picture
//! sets so the next CPU present cannot overwrite or cancel the previous one.
//!
//! Where the title presents more planes than its picture (`crate::planes`:
//! its interface, of another size), frames are generated from the picture
//! alone, at its own size. The other planes are copied into textures of
//! ours at the present, since the title draws into its own again before
//! the last of the frame's pictures is shown, and every picture shown is
//! drawn over the window with those copies blended over it: the generated
//! ones carry the interface of the frame they lead up to, and no interface
//! goes through the generation.
//!
//! A count asked for is taken at the title's next present ([`switch`]),
//! the one point where nothing of ours is between two of its frames but
//! what still waits to be shown of the last, which every present catches
//! up with:
//!
//! - on (NGX or FSR): the presenting side ([`Presenting`]) is made there
//!   and the pacer started; inputs gathered before are let go, so the first
//!   frame generated to is one whose dispatch was copied after; the feature
//!   is made at the first frame with inputs;
//! - off: what waits of the last frame is caught up with, our lists are
//!   waited for, and the presenting side, the feature, our pictures and
//!   input copies are released; the title's presents go the plain way, as
//!   in a run that never had frame generation;
//! - from one count to another (NGX): the feature stays, since the count is
//!   given to it with each evaluation (`DLSSG.MultiFrameCount`), not at its
//!   making; our pictures are made again for the new count and its next
//!   evaluation starts anew;
//! - Streamline on, off, or from one count to another: it is given the new
//!   options ([`crate::streamline::dlssg`]); it keeps its resources while
//!   off;
//! - from one generator to the other: the other's feature is made at the
//!   next frame with inputs, and the one before goes once the lists that
//!   named it have run; the generation starts anew.
//!
//! A generator given up after failures ([`give_up`]) goes off at the next
//! present and stays off: a count asked of it later is not taken, and
//! [`offered`] says why. A feature a generator refuses to make is not asked
//! of it again for the same picture, render size and flags; it steps aside
//! meanwhile, and the other does not take over.

use std::collections::VecDeque;
mod cadence;
pub(crate) mod output;

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_FENCE_FLAG_NONE, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_TEXTURE2D,
    D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_FLAG_NONE,
    D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET,
    D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATES, ID3D12CommandAllocator, ID3D12Fence,
    ID3D12GraphicsCommandList, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain3;
use windows::core::Interface;

use crate::dlss::{Map, Params, succeeded};
use crate::host::{Host, HostList, transition};
use crate::object::This;

/// `NVSDK_NGX_Feature_FrameGeneration`.
const NGX_FEATURE_FRAME_GENERATION: i32 = 11;

fn color_buffers_hdr(format: i32, hdr_active: bool) -> bool {
    format == DXGI_FORMAT_R16G16B16A16_FLOAT.0
        || (format == DXGI_FORMAT_R10G10B10A2_UNORM.0 && hdr_active)
}

#[cfg(test)]
mod hdr_tests {
    use super::*;

    #[test]
    fn color_buffers_hdr_tracks_scrgb_and_active_hdr10_pq() {
        assert!(color_buffers_hdr(DXGI_FORMAT_R16G16B16A16_FLOAT.0, false));
        assert!(color_buffers_hdr(DXGI_FORMAT_R16G16B16A16_FLOAT.0, true));
        assert!(color_buffers_hdr(DXGI_FORMAT_R10G10B10A2_UNORM.0, true));
        assert!(!color_buffers_hdr(DXGI_FORMAT_R10G10B10A2_UNORM.0, false));
        assert!(!color_buffers_hdr(windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM.0, true));
    }
}

/// Shared ceiling for the existing 4x paths, including MVFG, Skodar and Streamline.
pub(crate) const MOST_GENERATED: u32 = 3;

/// One rendered frame plus at most five generated frames on native NGX.
const NGX_MOST_GENERATED: u32 = 5;

/// Only extend the ceiling for a recognised Blackwell adapter. Capability queries that
/// return fewer frames still win. The memory and older-card limits remain in most_now.
fn native_ngx_count(vendor: u32, device: u32, reported: u32) -> u32 {
    let blackwell = crate::vendor::ada_or_blackwell(vendor, device) && !crate::vendor::ada(vendor, device);
    let limit = if blackwell { NGX_MOST_GENERATED } else { MOST_GENERATED };
    reported.clamp(1, limit)
}

/// The state our input copies are in between the lists that use them.
const INPUT_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;

/// The state our pictures (the kept frame and the generated ones) are in
/// between the lists that use them: the two they are shown from, a copy
/// where a picture has the window's size and nothing lies over it, a draw
/// where not.
const PICTURE_REST: D3D12_RESOURCE_STATES =
    D3D12_RESOURCE_STATES(D3D12_RESOURCE_STATE_COPY_SOURCE.0 | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0);

/// The state our copies of the planes over the picture are in between the
/// lists that use them: the one they are drawn from.
const OVER_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;

/// Evaluations that fail in a row before a generator is given up for the
/// run.
const FAILURES_TO_GIVE_UP: u32 = 8;

/// The frames FSR generates to one of the title's: the one between two of
/// them (`frame-interpolation.md`).
const FSR_MOST: u32 = 1;

/// What generates the frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generator {
    /// "DLSS" to players: NVIDIA's, through NGX; or through Streamline
    /// ([`crate::streamline`], `LARP_FG_BACKEND=streamline`), which then also
    /// shows the frames. Settings value `dlss` (1).
    Dlss,
    /// AMD's, through its FidelityFX runtime ([`crate::fsrfg`]).
    Fsr,
    /// The layer's own, from the title's motion vectors ([`crate::mvfg`]).
    Mvfg,
    /// DittoSR's, through its runtime, on the same path as AMD's
    /// ([`crate::ffx::Library::Ditto`]); one frame to each of the title's.
    /// Named only, never the default.
    Ditto,
    /// "Skodar" to players: NVIDIA's, through Streamline, whose swap chain
    /// shows and paces the frames ([`crate::skodar`], the larp-framegen
    /// build's); chosen at the start, named (settings value `skodar`, 5, or
    /// the old `streamline`) or by Automatic on an RTX 40/50 card
    /// ([`crate::skodar`]'s `choose_automatically`).
    Skodar,
}

/// The generators.
const GENERATORS: usize = 5;

impl Generator {
    const ALL: [Generator; GENERATORS] =
        [Generator::Dlss, Generator::Fsr, Generator::Mvfg, Generator::Ditto, Generator::Skodar];

    fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Generator::Dlss => "DLSS",
            Generator::Fsr => "FSR",
            Generator::Mvfg => "MVFG",
            Generator::Ditto => "DittoSR",
            Generator::Skodar => "Skodar",
        }
    }

    /// The FidelityFX runtime of a generator on the FSR path.
    fn library(self) -> crate::ffx::Library {
        match self {
            Generator::Ditto => crate::ffx::Library::Ditto,
            _ => crate::ffx::Library::Amd,
        }
    }
}

/// The count last given to [`ask`].
static ASKED: AtomicU32 = AtomicU32::new(0);

/// The generator last given to [`ask_generator`]: 1 DLSS, 2 FSR, 3 MVFG, 0 the
/// default.
static ASKED_GENERATOR: AtomicU32 = AtomicU32::new(0);

/// [`prepare`]'s findings by generator: the most frames it generates to one
/// of the title's, or why it is not there.
static OFFERED: [OnceLock<Result<u32, String>>; GENERATORS] = [const { OnceLock::new() }; GENERATORS];

/// The versions of FSR frame generation AMD's runtime offers on the card,
/// newest first; and the one it runs for the last context made.
static FSR_VERSIONS: OnceLock<Vec<String>> = OnceLock::new();
static FSR_RUNS: Mutex<Option<String>> = Mutex::new(None);

/// Why a generator was given up for the run, once it was.
static GAVE_UP: [OnceLock<String>; GENERATORS] = [const { OnceLock::new() }; GENERATORS];

/// Frame generation does without [`prepare`] only where the layer does not
/// answer the title's upscaler.
const NO_UPSCALER: &str =
    "the layer does not answer the title's upscaler, and the frame's depth and motion vectors come from its dispatch";

const NO_CAMERA_HOOK: &str = "no hook for this build (the title's viewport records): no camera";

/// What [`prepare`] found for `generator`; Skodar's asked anew where it
/// found it (the driver says its most once the swap chain is made, and the
/// swap chain's proxy may fail after).
fn found(generator: Generator) -> Option<Result<u32, String>> {
    let found = OFFERED[generator.index()].get().cloned();
    match found {
        Some(Ok(_)) if generator == Generator::Skodar => Some(available_skodar()),
        found => found,
    }
}

/// `generator` can generate in this run.
fn can(generator: Generator) -> bool {
    GAVE_UP[generator.index()].get().is_none() && matches!(found(generator), Some(Ok(_)))
}

/// The most frames `generator` can generate to one of the title's, or why
/// it cannot in this run.
fn offered_by(generator: Generator) -> Result<u32, String> {
    if let Some(why) = GAVE_UP[generator.index()].get() {
        return Err(format!("given up for the rest of the run: {why}"));
    }
    found(generator).unwrap_or_else(|| Err(NO_UPSCALER.to_owned())).map(|most| most_now(generator, most))
}

/// The most frames DLSS generates to one of the title's as Streamline last
/// said with its frame generation on (0: not said yet). [`prepare`] asks
/// before the swap chain is made, when Streamline may not know.
static DLSS_MOST: AtomicU32 = AtomicU32::new(0);

/// `offered`, what [`prepare`] found for `generator`, or for DLSS what
/// Streamline has said since.
fn most_now(generator: Generator, offered: u32) -> u32 {
    // Past what the card reports with the RTX 40 unlock on (`crate::mfg_unlock`).
    let most = if crate::mfg_unlock::lifts(generator) { MOST_GENERATED } else { most_of(generator, offered, DLSS_MOST.load(Relaxed)) };
    let turing_or_ampere = crate::vendor::turing_or_ampere(crate::vendor::vendor(), crate::vendor::device());
    let most = rtx_40_cap(generator, most, crate::vendor::rtx_40_card(), unlock_cap());
    small_card(rtx_20_30(generator, most, turing_or_ampere), crate::vendor::own_mb())
}

/// `LARP_FG_UNLOCK_CAP=2` (off): DLSS frame generation on an RTX 40 card held to its own 2x, the MFG
/// Unlocker or the built-in unlock on or not (issue #351). Read once.
fn unlock_cap() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_FG_UNLOCK_CAP").is_ok_and(|v| v.trim() == "2");
        if on {
            tracing::info!("frame generation: DLSS held to 2x on RTX 40 cards (LARP_FG_UNLOCK_CAP=2)");
        }
        on
    })
}

/// `most` held to one generated frame (2x) for DLSS frame generation (the layer's or Skodar's) on an
/// RTX 40 card (`rtx_40`) with `LARP_FG_UNLOCK_CAP=2` (`cap`); else as it is.
fn rtx_40_cap(generator: Generator, most: u32, rtx_40: bool, cap: bool) -> u32 {
    if cap && past_card(generator, most, rtx_40) { 1 } else { most }
}

/// Whether `count` generated frames by `generator` are past what the card's own DLSS frame
/// generation makes: more than one (3x, 4x) by DLSS or Skodar on an RTX 40 card (`rtx_40`), whose
/// own most is 2x; there they come from the MFG Unlocker or the built-in unlock.
fn past_card(generator: Generator, count: u32, rtx_40: bool) -> bool {
    rtx_40 && count > 1 && matches!(generator, Generator::Dlss | Generator::Skodar)
}

/// The words for [`past_card`]'s case, in the log and the menu.
const PAST_CARD: &str = "3x/4x on RTX 40 is unsupported by NVIDIA and can hang the card; 2x is the card's own maximum";

/// Frame generation by `generator` turned on at `count` generated to each frame: a warning where
/// that is past the card's own ([`past_card`]), once a run for each count (issue #351: 4x through
/// the MFG Unlocker on an RTX 4080 ended in a GPU hang about every half hour).
fn warn_past_card(generator: Generator, count: u32) {
    static SAID: AtomicU32 = AtomicU32::new(0);
    if !past_card(generator, count, crate::vendor::rtx_40_card()) {
        return;
    }
    let bit = 1 << count.min(31);
    if SAID.fetch_or(bit, Relaxed) & bit == 0 {
        tracing::warn!(
            generated_each = count,
            "{} frame generation at {}x: {PAST_CARD} (LARP_FG_UNLOCK_CAP=2 holds it to 2x)",
            generator.name(),
            count + 1
        );
    }
}

/// `most` held to one generated frame (2x) for DLSS frame generation (the layer's or Skodar's) on an
/// RTX 20/30 card (`turing_or_ampere`): DLSS frame generation runs there only through the MFG Unlocker
/// (NGX then says it is available), and at most 2x (owner, 1.4: "RTX 20/30 with the unlocker, then at
/// most 2x"), whatever the unlocked model reports. The layer's other generators keep their own most.
fn rtx_20_30(generator: Generator, most: u32, turing_or_ampere: bool) -> u32 {
    if turing_or_ampere && matches!(generator, Generator::Dlss | Generator::Skodar) { most.min(1) } else { most }
}

/// Why `generator` makes at most `most` (fewer than asked) on this card, in one line for the menu.
fn why_most(generator: Generator, most: u32) -> &'static str {
    let (vendor, device) = (crate::vendor::vendor(), crate::vendor::device());
    let own_mb = crate::vendor::own_mb();
    match generator {
        Generator::Fsr | Generator::Ditto => "FSR frame generation makes one picture to each frame (MVFG makes up to 4x)",
        _ if most <= 1 && own_mb != 0 && own_mb < SMALL_CARD_MB && !small_card_lifted() => {
            "cards under 10 GB are held to 2x (3x and 4x filled 8 GB cards until the driver reset them; \
             LARP_FG_SMALL_CARD_ANY=1 lifts it)"
        }
        Generator::Dlss | Generator::Skodar if crate::vendor::turing_or_ampere(vendor, device) => {
            "DLSS frame generation makes 2x on RTX 20/30 cards (MVFG makes up to 4x)"
        }
        Generator::Dlss | Generator::Skodar if asked() > MOST_GENERATED => {
            "5x and 6x require LARP_FG_PRESENT_QUEUE=1 and native DLSS (NGX) on RTX 50 with a compatible driver and model"
        }
        Generator::Dlss | Generator::Skodar => {
            "DLSS 3x and 4x need an RTX 50 card, or an RTX 40 with the MFG Unlocker or with the row RTX 40: DLSS 3x and 4x on \
             (MVFG makes up to 4x)"
        }
        Generator::Mvfg => "MVFG makes up to 4x",
    }
}

/// Below this much of the card's own memory frame generation shows at most 2x.
pub(crate) const SMALL_CARD_MB: u32 = 10 * 1024;

/// `most` held to one generated frame (2x) on a card with less than [`SMALL_CARD_MB`] of its own
/// memory (`own_mb`, 0: not known yet), said once: 3x and 4x keep more full-size frames on the card,
/// and a card that reports 8 GB filled its memory with them (and Ray Reconstruction) and was reset
/// by the driver every few minutes (a player's three logs, 1.2.4.2). The owner's rule: no setting
/// may break the game. Kept in 1.4, when the other limits on frame generation went, as a safety net
/// against that device removal (#322 and #323 too: DLSS frame generation on cards at their memory
/// budget). `LARP_FG_SMALL_CARD_ANY=1` lifts it (testing).
fn small_card(most: u32, own_mb: u32) -> u32 {
    if most <= 1 || own_mb == 0 || own_mb >= SMALL_CARD_MB || small_card_lifted() {
        return most;
    }
    if ASKED.load(Relaxed) > 1 {
        larp_core::sense::fixed(
            "frame_generation",
            format!("{}x", ASKED.load(Relaxed) + 1),
            &format!("the card has {own_mb} MB of its own memory: past 2x it fills and the driver resets the card"),
            "2x",
        );
    }
    1
}

/// `LARP_FG_SMALL_CARD_ANY=1`: [`small_card`] holds nothing back (testing).
fn small_card_lifted() -> bool {
    static LIFTED: OnceLock<bool> = OnceLock::new();
    *LIFTED.get_or_init(|| larp_core::switch::on("LARP_FG_SMALL_CARD_ANY"))
}

/// [`most_now`] with what Streamline said (`said`, 0: nothing).
fn most_of(generator: Generator, offered: u32, said: u32) -> u32 {
    match (generator, said) {
        // The initial offer is already bounded by its backend in available_dlss.
        (Generator::Dlss, 0) => offered.min(NGX_MOST_GENERATED),
        (Generator::Dlss, current) => current.min(MOST_GENERATED),
        _ => offered.min(MOST_GENERATED),
    }
}

/// The swap chain's back buffers for frame generation that shows up to
/// `most` generated frames and the title's own for each of its frames:
/// two where it is one (2x) or none, else one more than the frames shown
/// per frame of the title (3x through 6x take 4 through 7), so that presents
/// do not wait on a buffer the screen still holds.
fn buffers_for(most: u32) -> u32 {
    if most > 1 { most + 2 } else { 2 }
}

/// Keep the original buffer budget through 4x. At creation, reserve extra back buffers
/// only for a requested higher rate. A later menu change can reuse the existing chain.
/// Interpolated textures are independent and are resized live by pictures_for.
fn dlss_buffers(offered: u32, requested: u32) -> u32 {
    buffers_for(offered.min(requested.clamp(MOST_GENERATED, NGX_MOST_GENERATED)))
}

/// The back buffers the swap chain is made with ([`buffers_for`]) by what
/// DLSS offers in this run ([`prepare`] runs before the swap chain is made),
/// at least `LARP_SWAP_BUFFERS`. A resize keeps the count it was made with.
pub(crate) fn swap_chain_buffers() -> u32 {
    static AT_LEAST: OnceLock<u32> = OnceLock::new();
    let at_least = *AT_LEAST.get_or_init(|| at_least_buffers(std::env::var("LARP_SWAP_BUFFERS").ok().as_deref()));
    // Skodar: three, as the larp-framegen build gave Streamline's swap
    // chain (its two and one more), where Streamline is in.
    let needed = if skodar_asked() && crate::skodar::reflex_ready() {
        SKODAR_BUFFERS
    } else {
        let most = |g: Generator| OFFERED[g.index()].get().and_then(|r| r.as_ref().ok().copied()).unwrap_or(1);
        // MVFG makes up to 4x on any card: its count where it is the one named.
        if ASKED_GENERATOR.load(Relaxed) == 3 {
            buffers_for(most(Generator::Mvfg))
        } else {
            // A saved 6x request can coexist with FSR, a smaller card, or a driver cap.
            // Use the effective rate before spending any extra memory on the swap chain.
            let extra = if asked() > MOST_GENERATED { wanted().1 } else { 0 };
            dlss_buffers(most(Generator::Dlss), extra)
        }
    };
    needed.max(at_least)
}

/// `LARP_SWAP_BUFFERS=2..4` (larp-amd 4.6.1, by way of cuddlyblanket/larp-frontier): the least
/// number of back buffers, so a present of a generated picture need not wait for a free one while
/// it holds the presenting side's lock. It only adds: a generator's own count stays. 0: unset.
fn at_least_buffers(text: Option<&str>) -> u32 {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else { return 0 };
    match text.parse::<u32>() {
        Ok(n @ 2..=4) => n,
        Ok(n) => {
            let held = n.clamp(2, 4);
            larp_core::sense::fixed("LARP_SWAP_BUFFERS", n, "outside 2 to 4", held);
            held
        }
        Err(_) => {
            larp_core::sense::fixed("LARP_SWAP_BUFFERS", text, "not a number 2 to 4", "unset");
            0
        }
    }
}

/// The generator [`ask_generator`] named, where it can run; else (and unless it named one) DLSS where
/// it can generate, else FSR where it can ([`pick`]).
/// [`chosen`] said that the generator named needs an NVIDIA card.
static SAID_NOT_NVIDIA: AtomicBool = AtomicBool::new(false);

fn chosen() -> Generator {
    let asked = ASKED_GENERATOR.load(Relaxed);
    let vendor = crate::vendor::vendor();
    let skodar_ok = crate::vendor::nvidia_only().is_ok();
    // DLSS or Skodar named on a card that is not NVIDIA's: the default's choice, said once.
    if ((asked == 1 && vendor != 0 && vendor != crate::vendor::NVIDIA) || (asked == 5 && !skodar_ok))
        && !SAID_NOT_NVIDIA.swap(true, Relaxed)
    {
        let why = format!("needs an NVIDIA card; this one is {}'s", crate::vendor::name(vendor));
        larp_core::sense::fixed("frame_generator", if asked == 1 { "dlss" } else { "skodar" }, &why, "automatic");
    }
    let nvidia = vendor == crate::vendor::NVIDIA;
    let missing = |g: Generator| matches!(found(g), Some(Err(_)));
    let generator = pick(asked, nvidia, skodar_ok, can, missing);
    // DLSS or Skodar named where it cannot run (an RTX 20/30 card without the MFG Unlocker, Streamline
    // refusing the card): what runs in its place, said once.
    if matches!(asked, 1 | 5) && nvidia && generator.index() + 1 != asked as usize && !SAID_IN_PLACE.swap(true, Relaxed) {
        let named = if asked == 1 { Generator::Dlss } else { Generator::Skodar };
        tracing::warn!(
            "frame generation: {} is not there on this card ({}); {} generates in its place",
            named.name(),
            offered_by(named).err().unwrap_or_default(),
            generator.name()
        );
    }
    generator
}

/// [`chosen`] said that another generator runs in place of the one named.
static SAID_IN_PLACE: AtomicBool = AtomicBool::new(false);

/// The generator for `asked` ([`ask_generator`]'s number) on a card that is NVIDIA's (`nvidia`), where
/// NVIDIA's features may be tried (`skodar_ok`), with what `can` generate and what is `missing` in this
/// run (what NGX, Streamline and AMD's runtime said, not the card's name). Automatic (0): DLSS where it
/// can (an RTX 40/50 card, or an RTX 20/30 one with the MFG Unlocker loaded), else FSR; Skodar is
/// Automatic's at the start where it loads (`crate::skodar::init`). DLSS or Skodar named where it is not
/// there (NGX says no on an RTX 20/30 card without the unlocker; Streamline, which checks the card
/// itself, refused it): what Automatic gives, where that can run; else the one named, which says why it
/// is not there. One that was there and was given up stays (no other generator over Streamline's swap
/// chain).
fn pick(asked: u32, nvidia: bool, skodar_ok: bool, can: impl Fn(Generator) -> bool, missing: impl Fn(Generator) -> bool) -> Generator {
    let automatic = if !can(Generator::Dlss) && can(Generator::Fsr) { Generator::Fsr } else { Generator::Dlss };
    match asked {
        1 if nvidia && !missing(Generator::Dlss) => Generator::Dlss,
        5 if skodar_ok && !missing(Generator::Skodar) => Generator::Skodar,
        1 | 5 if can(automatic) => automatic,
        1 if nvidia => Generator::Dlss,
        2 => Generator::Fsr,
        3 => Generator::Mvfg,
        4 => Generator::Ditto,
        5 if skodar_ok => Generator::Skodar,
        _ => automatic,
    }
}

/// The generator that generates when frames are asked for, and the most
/// frames it can generate to one of the title's (native DLSS 1 to 5, FSR 1), or
/// why there is no frame generation in this run (no upscaler of the
/// layer's, no camera hook, no Streamline, no AMD runtime, given up after
/// failures, ...).
pub fn offered() -> Result<(Generator, u32), String> {
    let generator = chosen();
    offered_by(generator).map(|most| (generator, most)).map_err(|why| {
        if ASKED_GENERATOR.load(Relaxed) == 0 {
            let fsr = offered_by(Generator::Fsr).err().unwrap_or_default();
            format!("DLSS: {why}; FSR: {fsr}")
        } else {
            format!("{}: {why}", generator.name())
        }
    })
}

/// Asks for `count` frames generated to each of the title's (0: off), from
/// any thread at any time; taken at the title's next present. What will be
/// generated: `count` within what [`offered`] says, 0 where it offers none.
pub fn ask(count: u32) -> u32 {
    ASKED.store(count.min(NGX_MOST_GENERATED), Relaxed);
    wanted().1
}

/// Asks for a generator (1 DLSS, 2 FSR, 3 MVFG, 4 DittoSR, 5 Skodar; `None`:
/// the default, DLSS where it can generate, else FSR), from any thread at
/// any time; taken at the title's next present. Skodar only generates where
/// it was asked for when the host device was made.
pub fn ask_generator(which: Option<u32>) {
    ASKED_GENERATOR.store(
        which.filter(|n| (1..=5).contains(n)).unwrap_or(0),
        Relaxed,
    );
}

/// Skodar is the generator asked for (read when the host device is made:
/// [`crate::skodar::wanted`]).
pub(crate) fn skodar_asked() -> bool {
    ASKED_GENERATOR.load(Relaxed) == 5
}

/// No generator was chosen ("Automatic"), and frames are to be generated:
/// where [`crate::skodar::init`] may choose Skodar by itself.
pub(crate) fn automatic_with_frames() -> bool {
    ASKED_GENERATOR.load(Relaxed) == 0 && asked() > 0
}

/// The swap chain's back buffers with Skodar.
const SKODAR_BUFFERS: u32 = 3;

/// For the settings menu: how frame generation stands against what was
/// asked for, and which generator generates; empty while none is asked for.
pub fn status() -> String {
    let asked = asked();
    if asked == 0 {
        return String::new();
    }
    let (generator, most) = match offered() {
        Ok(found) => found,
        Err(why) => return format!("Not there: {why}."),
    };
    // The layer's upscaler, whose dispatch gives the inputs: as the title
    // was last told, without fixing what it is told first.
    // Upscaler off: the game's TAA pass gives the inputs (`crate::gametaa`).
    if !crate::dlss::on() && crate::dlss::own_scale().is_some() && !crate::gametaa::inputs_given() && running().is_some() {
        return "Waits for the game's TAA pass to give it its inputs.".to_owned();
    }
    let count = asked.min(most);
    let mut said = if (running(), generated_each()) != (Some(generator), count) {
        format!("{}: taken at the title's next present.", generator.name())
    } else {
        match generator {
            Generator::Dlss if crate::streamline::active() => {
                format!("DLSS generates {count} to each frame ({}x); Streamline shows and paces them.", count + 1)
            }
            Generator::Dlss => format!("DLSS generates {count} to each frame ({}x).", count + 1),
            Generator::Fsr => format!("FSR generates {count} to each frame ({}x), by {}.", count + 1, fsr_version()),
            Generator::Mvfg => format!("MVFG generates {count} to each frame ({}x).", count + 1),
            Generator::Ditto => format!("DittoSR generates {count} to each frame ({}x).", count + 1),
            Generator::Skodar => {
                let each = count.min(crate::skodar::generating().max(1));
                format!(
                    "Skodar generates {each} to each frame ({}x); the driver showed {} for the last.",
                    each + 1,
                    crate::skodar::shown_each()
                )
            }
        }
    };
    if asked > most {
        said.push_str(&format!(" Its most here is {}x: {}.", most + 1, why_most(generator, most)));
    }
    if past_card(generator, count, crate::vendor::rtx_40_card()) {
        said.push_str(&format!(" {PAST_CARD}."));
    }
    said
}

/// The version of FSR frame generation that runs: the one AMD's runtime
/// named for the last context made, else the newest it offers, which it
/// makes unless told otherwise.
fn fsr_version() -> String {
    held(&FSR_RUNS).clone().unwrap_or_else(|| {
        FSR_VERSIONS.get().and_then(|v| v.first()).map_or_else(|| "?".to_owned(), |v| format!("{v} (offered)"))
    })
}

/// What was asked for: frames generated to each of the title's (0: off).
pub fn asked() -> u32 {
    ASKED.load(Relaxed)
}

/// The generator asked for, and the count asked for within what it offers.
fn wanted() -> (Generator, u32) {
    let generator = chosen();
    match found(generator) {
        Some(Ok(most)) if can(generator) => (generator, asked().min(most_now(generator, most))),
        _ => (generator, 0),
    }
}

/// The frames generated to each of the title's as of its last present (0:
/// off), and the generator (its index and one; 0: off); changed only by
/// [`switch`], under the lock of [`PRESENTING`], which holds a presenting
/// side exactly while they are not 0.
static GENERATED_EACH: AtomicU32 = AtomicU32::new(0);
static RUNNING: AtomicU32 = AtomicU32::new(0);

/// The frames generated to each of the title's now (0: off).
pub fn generated_each() -> u32 {
    GENERATED_EACH.load(Relaxed)
}

/// The generator that generates now.
pub fn running() -> Option<Generator> {
    Generator::ALL.into_iter().find(|g| g.index() as u32 + 1 == RUNNING.load(Relaxed))
}

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// The title's camera for the frame it is drawing: its camera matrix (rows
/// right, up, back and position in the world; a point of the camera's
/// space times the matrix is the point in the world) and its projection's
/// near and far distance, vertical field of view in degrees and aspect.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub matrix: [[f32; 4]; 4],
    pub near: f32,
    pub far: f32,
    pub fov_degrees: f32,
    pub aspect: f32,
}

static CAMERA_SOURCE: OnceLock<fn() -> Option<Camera>> = OnceLock::new();

/// The title's camera read now, on the calling thread (as [`dispatched`] reads it), if a source is
/// set (`crate::gametaa`).
pub(crate) fn camera_now() -> Option<Camera> {
    CAMERA_SOURCE.get().and_then(|read| read())
}

/// Sets what reads the title's camera on the thread that records its
/// upscaler dispatch. Without one no frame is generated.
pub fn set_camera_source(source: fn() -> Option<Camera>) {
    let _ = CAMERA_SOURCE.set(source);
}

/// Whether the field of view option (`apps/larp` `fov`, Skodar's) made the
/// camera's field of view other than the title's: the title still gives its
/// upscaler its own, so the viewport record's is taken in its place.
static FOV_CHANGED: AtomicBool = AtomicBool::new(false);

/// What `apps/larp` `fov` did at the camera's last perspective: changed the
/// field of view or not.
pub fn set_fov_changed(changed: bool) {
    FOV_CHANGED.store(changed, Relaxed);
}

/// The vertical field of view (radians) of the upscaler dispatch whose
/// planes are `planes` and whose field of view the title gave as `given`:
/// `given`, or, while the layer changes the camera's, the viewport record's
/// where the record is the dispatch's camera (the same planes).
pub(crate) fn dispatch_fov(planes: [f32; 2], given: f32) -> f32 {
    if !FOV_CHANGED.load(Relaxed) {
        return given;
    }
    let Some(camera) = CAMERA_SOURCE.get().and_then(|read| read()) else { return given };
    let close = |a: f32, b: f32| (a - b).abs() <= 1e-3 * a.abs().max(b.abs());
    let (near, far) = (camera.near.min(camera.far), camera.near.max(camera.far));
    let (least, most) = (planes[0].min(planes[1]), planes[0].max(planes[1]));
    let fov = camera.fov_degrees.to_radians();
    if close(near, least) && close(far, most) && fov > 0.01 && fov < 3.1 { fov } else { given }
}

/// Asks each generator whether it is there, and keeps the answers for
/// [`offered`]: NGX, once [`crate::dlss::prepare`] made it ready (or
/// Streamline, set up when the host device was made, where it is the
/// backend), and AMD's runtime, once [`crate::ffx::prepare`] loaded it.
/// The lines to print: each generator's answer, and what frame generation
/// starts with.
pub fn prepare() -> Vec<String> {
    let mut lines = Vec::new();
    for generator in Generator::ALL {
        let found = OFFERED[generator.index()]
            .get_or_init(|| match generator {
                Generator::Dlss => available_dlss(),
                Generator::Fsr => available_fsr(),
                Generator::Ditto => available_ditto(),
                Generator::Mvfg => available_mvfg(),
                Generator::Skodar => available_skodar(),
            })
            .clone();
        let name = generator.name();
        lines.push(match found {
            // Streamline says its most once the swap chain is made; 1 until then.
            Ok(_) if generator == Generator::Skodar && !crate::skodar::most_known() => format!(
                "frame generation by {name} available: how many it generates to each frame is known once Streamline's \
                 swap chain is made; frames shown by Streamline's swap chain"
            ),
            Ok(most) => format!(
                "frame generation by {name} available: at most {most} generated to each frame of the title ({}x){}",
                most + 1,
                match generator {
                    Generator::Dlss | Generator::Mvfg | Generator::Ditto => String::new(),
                    Generator::Fsr => format!("; versions {}", FSR_VERSIONS.get().map_or(String::new(), |v| v.join(", "))),
                    Generator::Skodar => "; frames shown by Streamline's swap chain".to_owned(),
                }
            ),
            Err(why) => format!("frame generation by {name} not there: {why}"),
        });
    }
    let ((generator, start), asked) = (wanted(), asked());
    let name = generator.name();
    lines.push(format!(
        "frame generation {}; changed in the layer's menu, made at the first present it is on for",
        match start {
            0 => "off at the start".to_owned(),
            _ if generator == Generator::Skodar && !crate::skodar::most_known() => format!(
                "by {name} at the start, {asked} generated to each frame asked ({}x; Streamline says its most at the \
                 first present)",
                asked + 1
            ),
            n if n < asked => format!("by {name} at the start, {n} generated to each frame ({}x; asked {}x)", n + 1, asked + 1),
            n => format!("by {name} at the start, {n} generated to each frame ({}x)", n + 1),
        },
    ));
    lines
}

/// The most frames DLSS generates to one of the title's, or why it is not
/// there: Streamline's frame generation where Streamline is the backend and
/// set up (it loads it only on a card and driver that support it), else
/// NGX's, as its capability parameters say (`crate::dlss::Ngx::fg`).
fn available_dlss() -> Result<u32, String> {
    if crate::hostcaps::pretend_pascal() {
        return Err("LARP_PRETEND_GPU=pascal: a GeForce GTX card has no DLSS frame generation".to_owned());
    }
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    if crate::streamline::active() {
        // One until Streamline says more ([`DLSS_MOST`]).
        return Ok(crate::streamline::dlssg_state().map_or(1, |(_, _, most)| most.clamp(1, MOST_GENERATED)));
    }
    let ngx = crate::dlss::ngx().ok_or("NGX is not ready (DLSS's line says why)")?;
    ngx.fg.clone().map(|most| {
        if output::enabled() {
            native_ngx_count(crate::vendor::vendor(), crate::vendor::device(), most)
        } else {
            most.clamp(1, MOST_GENERATED)
        }
    })
}

/// The most frames Skodar's frame generation makes to one of the title's,
/// or why it is not there. Needs no camera of the title's: its constants
/// come from the upscaler dispatch alone.
fn available_skodar() -> Result<u32, String> {
    crate::skodar::offered().map(|most| most.clamp(1, MOST_GENERATED))
}

/// The layer's own generator needs only the frame's inputs, which come with
/// the title's upscaler dispatch.
fn available_mvfg() -> Result<u32, String> {
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    Ok(crate::mvfg::MOST)
}

/// The most frames FSR generates to one of the title's, or why it is not
/// there: AMD's runtime, and a version of its frame generation for the card.
/// The most frames DittoSR generates to one of the title's, or why it is
/// not there: its runtime. It lists no frame generation versions; whether
/// it makes a context (its ini's `frame_gen=1`) is found when one is made.
fn available_ditto() -> Result<u32, String> {
    crate::ffx::prepare(crate::ffx::Library::Ditto).map_err(|why| format!("DittoSR is not there: {why}"))?;
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    Ok(FSR_MOST)
}

fn available_fsr() -> Result<u32, String> {
    let amd = crate::ffx::Library::Amd;
    crate::ffx::prepare(amd).map_err(|why| format!("AMD's FidelityFX runtime is not there: {why}"))?;
    if CAMERA_SOURCE.get().is_none() {
        return Err(NO_CAMERA_HOOK.to_owned());
    }
    let versions: Vec<String> =
        crate::ffx::versions(amd, crate::ffx::CREATE_FRAMEGENERATION).into_iter().map(|(_, name)| name).collect();
    if versions.is_empty() {
        return Err("AMD's FidelityFX runtime offers no frame generation on this card".to_owned());
    }
    let _ = FSR_VERSIONS.set(versions);
    Ok(FSR_MOST)
}

/// What the layer's answer to the title's upscaler dispatch (DLSS's or
/// FSR's) knows of the frame; with the upscaler off, what the game's TAA
/// pass gives of it (`crate::gametaa`).
pub(crate) struct Dispatched {
    /// The title's depth and motion vector textures.
    pub depth: This,
    pub vectors: This,
    pub render: [u32; 2],
    pub upscale: [u32; 2],
    pub vectors_scale: [f32; 2],
    /// As passed to the upscaler, in render pixels.
    pub jitter: [f32; 2],
    pub reset: bool,
    /// The two plane distances of the description (the title swaps them
    /// when its depth is inverted) and its vertical field of view, radians.
    pub planes: [f32; 2],
    pub fov: f32,
    pub depth_inverted: bool,
    pub vectors_jittered: bool,
    pub vectors_at_output: bool,
}

/// Our copies of a frame's depth and motion vectors. Whoever names them in
/// a list holds a share until the list has run.
struct InputCopies {
    depth: ID3D12Resource,
    vectors: ID3D12Resource,
    /// Width, height and format of the title's two textures.
    made_for: [(u64, u32, i32); 2],
}

/// A frame's inputs, from its dispatch to its present.
struct Inputs {
    copies: Arc<InputCopies>,
    render: [u32; 2],
    /// The part of the motion vector texture the frame uses.
    vectors_size: [u32; 2],
    vectors_scale: [f32; 2],
    jitter: [f32; 2],
    reset: bool,
    planes: [f32; 2],
    fov: f32,
    depth_inverted: bool,
    vectors_jittered: bool,
    vectors_at_output: bool,
    camera: Option<Camera>,
}

/// Pairs of copies taken in turn, one a frame ([`input_copies`]).
const COPY_SETS: usize = 4;

/// Our copies, all made for the same two textures of the title, and the
/// next to write. A frame's copies are written while the work of an
/// earlier frame may still read its own: Streamline's frame generation
/// reads its tags on the card in work of its own, on its own queue and
/// later than the present when frames run long, and a pair written again
/// under that read races it across queues. Taken in turn, a pair is
/// written again only [`COPY_SETS`] frames after it was last given.
struct CopySets {
    sets: Vec<Arc<InputCopies>>,
    next: usize,
}

static COPIES: Mutex<CopySets> = Mutex::new(CopySets { sets: Vec::new(), next: 0 });

/// Presents a pair of copies is kept for after Skodar gave it to
/// Streamline ([`SKODAR_KEPT`]).
const SKODAR_KEEP: usize = 8;

/// The copies given to Streamline by Skodar at each of the last
/// [`SKODAR_KEEP`] presents, newest last (none where a present gave none).
/// Streamline's frame generation reads its tags (valid until the present)
/// on the card after the present, in work of its own no list of ours waits
/// for: a pair let go at once may be freed while that work still reads it
/// (when the title makes its depth and motion vectors again and the copies
/// are made again). Kept this many presents, a pair is let go only after
/// the card is done with it.
static SKODAR_KEPT: Mutex<VecDeque<Option<Box<dyn std::any::Any + Send>>>> = Mutex::new(VecDeque::new());

/// Inputs by the title list their dispatch was recorded into, until that
/// list is submitted; and whether there are any.
static PENDING: Mutex<Vec<(usize, Inputs)>> = Mutex::new(Vec::new());
static PENDING_ANY: AtomicBool = AtomicBool::new(false);

/// The inputs of the dispatch last submitted, until a present takes them.
static SUBMITTED: Mutex<Option<Inputs>> = Mutex::new(None);

// Since the last report.
/// By generator ([`Generator::index`]).
static GENERATED: [AtomicU64; GENERATORS] = [const { AtomicU64::new(0) }; GENERATORS];
static PRESENTED: AtomicU64 = AtomicU64::new(0);
static TITLE_FRAMES: AtomicU64 = AtomicU64::new(0);
/// As [`PRESENTED`], [`TITLE_FRAMES`] and [`DROPPED`] (by the layer's own
/// presenting), never reset: for [`say_running`].
static PRESENTS_RUN: AtomicU64 = AtomicU64::new(0);
static FRAMES_RUN: AtomicU64 = AtomicU64::new(0);
static DROPPED_RUN: AtomicU64 = AtomicU64::new(0);

/// `n` generated pictures let go unshown.
fn dropped(n: u64) {
    DROPPED.fetch_add(n, Relaxed);
    DROPPED_RUN.fetch_add(n, Relaxed);
}
/// By generator.
static FAILED: [AtomicU64; GENERATORS] = [const { AtomicU64::new(0) }; GENERATORS];
static NO_INPUTS: AtomicU64 = AtomicU64::new(0);
static NO_CAMERA: AtomicU64 = AtomicU64::new(0);
static STEPPED_ASIDE: AtomicU64 = AtomicU64::new(0);
static RESETS: AtomicU64 = AtomicU64::new(0);
static LATE: AtomicU64 = AtomicU64::new(0);
static DROPPED: AtomicU64 = AtomicU64::new(0);
static COPIED: AtomicU64 = AtomicU64::new(0);
static UNSUBMITTED: AtomicU64 = AtomicU64::new(0);
/// Since the start; by generator.
static FEATURES: AtomicU64 = AtomicU64::new(0);
static COPIES_MADE: AtomicU64 = AtomicU64::new(0);

fn describe(texture: &ID3D12Resource) -> (D3D12_RESOURCE_DESC, (u64, u32, i32)) {
    // SAFETY: a live resource.
    let desc = unsafe { texture.GetDesc() };
    (desc, (desc.Width, desc.Height, desc.Format.0))
}

/// A texture of ours like `desc`, in `state`.
pub(crate) fn texture(desc: &D3D12_RESOURCE_DESC, state: D3D12_RESOURCE_STATES) -> Option<ID3D12Resource> {
    let host = crate::host::host()?;
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: plain creation of a texture.
    match unsafe { host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, desc, state, None, &mut made) } {
        Ok(()) => made.inspect(|t| {
            crate::hostmem::committed(crate::hostmem::Pool::FrameGen, &heap, t);
            crate::residency::set_resource(&host.device, t, crate::residency::Priority::Critical);
        }),
        Err(e) => {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    error = %e,
                    width = desc.Width,
                    height = desc.Height,
                    format = desc.Format.0,
                    "frame generation: a texture of ours could not be made (said once)"
                );
            }
            None
        }
    }
}

/// Our copies for a depth and a motion vector texture of the title: the
/// ones there are if they fit, else new ones.
fn input_copies(depth: &ID3D12Resource, vectors: &ID3D12Resource) -> Option<Arc<InputCopies>> {
    let (depth_desc, depth_key) = describe(depth);
    let (vectors_desc, vectors_key) = describe(vectors);
    let mut slot = held(&COPIES);
    if slot.sets.first().is_some_and(|c| c.made_for != [depth_key, vectors_key]) {
        // Made for other textures: let go here; whoever still holds a pair
        // keeps it ([`SKODAR_KEPT`], the lists, Streamline's side).
        slot.sets.clear();
        slot.next = 0;
    }
    if copies_free_only() {
        let held: Vec<bool> = slot.sets.iter().map(|s| Arc::strong_count(s) > 1).collect();
        match free_set(&held, slot.next, COPY_SETS) {
            Some(at) => {
                slot.next = (at + 1) % slot.sets.len();
                return Some(slot.sets[at].clone());
            }
            None if slot.sets.len() >= COPY_SETS_MOST => {
                // Every set held: the oldest in turn, as without the switch.
                if COPY_SETS_ALL_HELD.fetch_add(1, Relaxed) == 0 {
                    tracing::warn!(
                        "frame generation: all {COPY_SETS_MOST} pairs of input copies still held; one written again in \
                         turn (LARP_FG_COPIES_FREE_ONLY; said once)"
                    );
                }
                let at = slot.next % slot.sets.len();
                slot.next = (at + 1) % slot.sets.len();
                return Some(slot.sets[at].clone());
            }
            None => {} // one more is made below
        }
    } else if slot.sets.len() >= COPY_SETS {
        let at = slot.next % COPY_SETS;
        slot.next = at + 1;
        return Some(slot.sets[at].clone());
    }
    // As the title's, less what only its own use needs: a copy is written
    // by copies and read by the feature.
    let like = |mut desc: D3D12_RESOURCE_DESC| {
        desc.Alignment = 0;
        desc.Flags &= D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL;
        desc
    };
    let made = Arc::new(InputCopies {
        depth: texture(&like(depth_desc), INPUT_REST)?,
        vectors: texture(&like(vectors_desc), INPUT_REST)?,
        made_for: [depth_key, vectors_key],
    });
    COPIES_MADE.fetch_add(1, Relaxed);
    tracing::debug!(
        depth = format_args!("{}x{} format {}", depth_key.0, depth_key.1, depth_key.2),
        motion_vectors = format_args!("{}x{} format {}", vectors_key.0, vectors_key.1, vectors_key.2),
        "frame generation: copies of the frame's depth and motion vectors made"
    );
    slot.sets.push(made.clone());
    slot.next = if copies_free_only() { 0 } else { slot.sets.len() % COPY_SETS };
    if copies_free_only() && slot.sets.len() > COPY_SETS {
        tracing::info!(
            sets = slot.sets.len(),
            "frame generation: every pair of input copies was still held; one more made (LARP_FG_COPIES_FREE_ONLY)"
        );
    }
    Some(made)
}

/// With [`copies_free_only`], the most pairs of input copies made: past
/// [`COPY_SETS`] only while every pair is still held. Each pair is some 30
/// to 45 MB at 1440p.
const COPY_SETS_MOST: usize = 6;

/// Frames that found every one of [`COPY_SETS_MOST`] pairs still held and
/// wrote one anyway (`LARP_FG_COPIES_FREE_ONLY`; the first is said).
static COPY_SETS_ALL_HELD: AtomicU64 = AtomicU64::new(0);

/// `LARP_FG_COPIES_FREE_ONLY=1` (off; after vodka 0.5.2): a pair of input
/// copies is written again only when nothing of ours holds it any more (a
/// list not yet done on the card, a present's retirement, Skodar's kept
/// presents), not by turn alone: where every pair is held one more is made,
/// up to [`COPY_SETS_MOST`]. Without it, a pair is written again
/// [`COPY_SETS`] frames after it was given whatever still reads it. Live (`larp_core::live`):
/// off again, pairs made past [`COPY_SETS`] stay unused until the copies are made anew.
fn copies_free_only() -> bool {
    larp_core::live::FG_COPIES_FREE_ONLY.on_or(copies_free_only_env)
}

fn copies_free_only_env() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_FG_COPIES_FREE_ONLY").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!(
                "LARP_FG_COPIES_FREE_ONLY=1: frame generation's input copies are written again only when no list or present still holds them (up to {COPY_SETS_MOST} pairs)"
            );
        }
        on
    })
}

/// The pair to write again of those made (`held`: whether each is still
/// held), from `next` in turn: the first not held, once `ready` pairs are
/// made; none if every one is held or fewer than `ready` are made (one
/// more is made then, up to [`COPY_SETS_MOST`]).
fn free_set(held: &[bool], next: usize, ready: usize) -> Option<usize> {
    let n = held.len();
    if n < ready {
        return None;
    }
    (0..n).map(|i| (next + i) % n).find(|&at| !held[at])
}

#[cfg(test)]
#[test]
fn a_held_pair_of_input_copies_is_not_written_again() {
    // Fewer than four made: another is made.
    assert_eq!(free_set(&[false, false], 0, 4), None);
    // In turn from `next`, past held pairs.
    assert_eq!(free_set(&[false; 4], 2, 4), Some(2));
    assert_eq!(free_set(&[false, true, true, false], 1, 4), Some(3));
    assert_eq!(free_set(&[false, true, true, true], 1, 4), Some(0));
    // All held: none (one more made, or the oldest at the most).
    assert_eq!(free_set(&[true; 5], 3, 4), None);
    assert_eq!(free_set(&[true, true, true, true, true, false], 0, 4), Some(5));
}

/// The title's upscaler dispatch was answered on `list`, the host side of
/// `title_list`: the frame's depth and motion vectors are copied where the
/// dispatch stands, and its camera is read.
pub(crate) fn dispatched(list: &HostList, title_list: This, d: &Dispatched) {
    // `LARP_CAMERA_PLACES`: the camera's position, once a frame, for the place service.
    if crate::place::camera_wanted()
        && let Some(c) = camera_now()
    {
        crate::place::note_camera(&c.matrix);
    }
    if generated_each() == 0 {
        return;
    }
    let _zone = larp_tracy::zone!("frame generation: copy the frame's inputs");
    let (Some(depth), Some(vectors)) = (crate::resource::host_resource(d.depth), crate::resource::host_resource(d.vectors)) else {
        return;
    };
    let Some(copies) = input_copies(depth, vectors) else { return };
    const COPY_SOURCE: u32 = 0x800;
    crate::list::uses(list, d.depth, COPY_SOURCE);
    crate::list::uses(list, d.vectors, COPY_SOURCE);
    // SAFETY: an open host list; the title's two textures in the layouts
    // it hands them to its upscaler in, which shaders read and so a copy
    // may (`crate::barriers`); our two, which every list leaves in their
    // state of rest.
    unsafe {
        list.list.ResourceBarrier(&[
            transition(&copies.depth, INPUT_REST, D3D12_RESOURCE_STATE_COPY_DEST),
            transition(&copies.vectors, INPUT_REST, D3D12_RESOURCE_STATE_COPY_DEST),
        ]);
        list.list.CopyResource(&copies.depth, depth);
        list.list.CopyResource(&copies.vectors, vectors);
        list.list.ResourceBarrier(&[
            transition(&copies.depth, D3D12_RESOURCE_STATE_COPY_DEST, INPUT_REST),
            transition(&copies.vectors, D3D12_RESOURCE_STATE_COPY_DEST, INPUT_REST),
        ]);
    }
    list.hold(Box::new(copies.clone()));
    COPIED.fetch_add(1, Relaxed);
    let inputs = Inputs {
        copies,
        render: d.render,
        vectors_size: if d.vectors_at_output { d.upscale } else { d.render },
        vectors_scale: d.vectors_scale,
        jitter: d.jitter,
        reset: d.reset,
        planes: d.planes,
        fov: d.fov,
        depth_inverted: d.depth_inverted,
        vectors_jittered: d.vectors_jittered,
        vectors_at_output: d.vectors_at_output,
        camera: CAMERA_SOURCE.get().and_then(|read| read()),
    };
    // (The list the submission will name: with calls written down, not the
    // title's, `crate::list::thin`; the title's otherwise.)
    let key = crate::list::submitted_as(title_list) as usize;
    let mut pending = held(&PENDING);
    // A list recorded again without having been submitted, and lists the
    // title threw away.
    pending.retain(|(k, _)| *k != key);
    if pending.len() >= 8 {
        pending.remove(0);
        UNSUBMITTED.fetch_add(1, Relaxed);
    }
    pending.push((key, inputs));
    PENDING_ANY.store(true, Relaxed);
}

/// The title submits `lists`, in this order, on the thread that presents:
/// on the card's queue now, or held by their queue and run by the next
/// present at the latest (`crate::queue::release_held`).
pub(crate) fn submitted(lists: &[This]) {
    if !PENDING_ANY.load(Relaxed) {
        return;
    }
    let mut pending = held(&PENDING);
    for &list in lists {
        if let Some(i) = pending.iter().position(|(k, _)| *k == list as usize) {
            let (_, mut inputs) = pending.remove(i);
            let mut submitted = held(&SUBMITTED);
            // A dispatch no present took: its reset still counts.
            inputs.reset |= submitted.as_ref().is_some_and(|earlier| earlier.reset);
            *submitted = Some(inputs);
        }
    }
    PENDING_ANY.store(!pending.is_empty(), Relaxed);
}

/// The title's camera as DLSS Ray Reconstruction takes it (`crate::dlss`),
/// read now, on the thread that records the upscaler dispatch: world to view
/// and view to clip (unjittered), row-major, row vectors (NVIDIA's DLSS-RR
/// guide: "row major order and use left multiplication"). `None` without a
/// camera hook or a camera that fits the dispatch's planes and field of view.
pub(crate) fn camera_matrices(planes: [f32; 2], fov: f32, depth_inverted: bool) -> Option<[[[f32; 4]; 4]; 2]> {
    let camera = CAMERA_SOURCE.get().and_then(|read| read())?;
    let view = View::of(&camera, planes, fov, depth_inverted)?;
    Some([single(&view.from_world), single(&view.to_clip)])
}

const SLFG_CAMERA: usize = 0;
const SLFG_DILATED: usize = 1;
const SLFG_JITTERED: usize = 2;

/// `LARP_SLFG_CAMERA`, `LARP_SLFG_DILATED`, `LARP_SLFG_JITTERED` (from GIMZZY's larp fork v3.0.0;
/// dev, unset: as before): DLSS-G's "camera motion included", "motion vectors dilated" and
/// "motion vectors jittered" set to 0 or 1 for both backends (NGX and Streamline), to try
/// ghosting or smearing in generated frames without a rebuild. Each read once; `default`
/// where unset or not a number.
fn slfg_flag(which: usize, default: u8) -> u8 {
    static READ: OnceLock<[Option<u8>; 3]> = OnceLock::new();
    let read = READ.get_or_init(|| {
        ["LARP_SLFG_CAMERA", "LARP_SLFG_DILATED", "LARP_SLFG_JITTERED"].map(|name| {
            let v = std::env::var(name).ok().and_then(|v| v.trim().parse::<u8>().ok()).map(|v| v.min(1));
            if let Some(v) = v {
                tracing::info!("frame generation: {name}={v} (DLSS-G motion flag set by hand)");
            }
            v
        })
    });
    read[which].unwrap_or(default)
}

type M4 = [[f64; 4]; 4];

fn mul(a: &M4, b: &M4) -> M4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn single(m: &M4) -> [[f32; 4]; 4] {
    m.map(|row| row.map(|v| v as f32))
}

/// A camera as the feature wants it. Vectors are rows and a matrix stands
/// to their right, as in the title: translation in the fourth row.
#[derive(Clone, Copy)]
struct View {
    /// Camera space to the world, and back.
    to_world: M4,
    from_world: M4,
    /// Camera space to clip space without jitter, and back.
    to_clip: M4,
    from_clip: M4,
    near: f32,
    far: f32,
    /// Radians.
    fov: f32,
    aspect: f32,
}

impl View {
    /// From the title's camera, if it is one: finite, its axes of length
    /// one and at right angles, and its projection the one the dispatch
    /// names.
    fn of(camera: &Camera, planes: [f32; 2], fov_given: f32, depth_inverted: bool) -> Option<View> {
        let m = camera.matrix;
        let axis = |i: usize| [f64::from(m[i][0]), f64::from(m[i][1]), f64::from(m[i][2])];
        let (right, up, back, at) = (axis(0), axis(1), axis(2), axis(3));
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let all = [right, up, back, at];
        if !all.iter().flatten().all(|v| v.is_finite()) {
            return None;
        }
        let unit = |a: [f64; 3]| (dot(a, a) - 1.0).abs() < 0.02;
        let square = |a: [f64; 3], b: [f64; 3]| dot(a, b).abs() < 0.02;
        if !(unit(right) && unit(up) && unit(back) && square(right, up) && square(up, back) && square(back, right)) {
            return None;
        }
        // Whichever way round the record has them (the title swaps the
        // dispatch's two when its depth is inverted).
        let (near, far) = (f64::from(camera.near.min(camera.far)), f64::from(camera.near.max(camera.far)));
        let fov = f64::from(camera.fov_degrees).to_radians();
        let aspect = f64::from(camera.aspect);
        if !(near > 0.0 && far > near && far.is_finite() && fov > 0.01 && fov < 3.1 && aspect > 0.1 && aspect < 10.0) {
            return None;
        }
        // The dispatch's planes and field of view come from this record.
        let (least, most) = (f64::from(planes[0].min(planes[1])), f64::from(planes[0].max(planes[1])));
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-3 * a.abs().max(b.abs());
        if !(close(near, least) && close(far, most) && close(fov, f64::from(fov_given))) {
            return None;
        }
        let to_world = [
            [right[0], right[1], right[2], 0.0],
            [up[0], up[1], up[2], 0.0],
            [back[0], back[1], back[2], 0.0],
            [at[0], at[1], at[2], 1.0],
        ];
        // The inverse of a rotation and a translation.
        let from_world = [
            [right[0], up[0], back[0], 0.0],
            [right[1], up[1], back[1], 0.0],
            [right[2], up[2], back[2], 0.0],
            [-dot(at, right), -dot(at, up), -dot(at, back), 1.0],
        ];
        // The camera looks down its negative third axis; depth runs from 0
        // at the near plane to 1 at the far one, or the other way round.
        let (sx, sy) = (1.0 / ((fov / 2.0).tan() * aspect), 1.0 / (fov / 2.0).tan());
        let (a, b) = if depth_inverted {
            (near / (far - near), near * far / (far - near))
        } else {
            (far / (near - far), near * far / (near - far))
        };
        let to_clip = [[sx, 0.0, 0.0, 0.0], [0.0, sy, 0.0, 0.0], [0.0, 0.0, a, -1.0], [0.0, 0.0, b, 0.0]];
        let from_clip = [[1.0 / sx, 0.0, 0.0, 0.0], [0.0, 1.0 / sy, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0 / b], [0.0, 0.0, -1.0, a / b]];
        Some(View { to_world, from_world, to_clip, from_clip, near: near as f32, far: far as f32, fov: fov as f32, aspect: aspect as f32 })
    }

    /// This camera's clip space to `other`'s.
    fn clip_to_clip_of(&self, other: &View) -> M4 {
        mul(&mul(&mul(&self.from_clip, &self.to_world), &other.from_world), &other.to_clip)
    }

    /// The camera in the world: its right, up and forward axes and its
    /// position.
    fn axes(&self) -> [[f32; 3]; 4] {
        let row = |i: usize, sign: f64| [0, 1, 2].map(|j| (self.to_world[i][j] * sign) as f32);
        [row(0, 1.0), row(1, 1.0), row(2, -1.0), row(3, 1.0)]
    }
}

/// A list of ours and its allocator, and our fence's value behind its
/// last run.
struct OwnList {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    sent: u64,
}

/// The pictures of ours a frame goes through: the title's own, kept until
/// it is shown, and the generated ones; and our copies of the planes the
/// title lays over its picture, each with the format it is read in.
struct Pictures {
    kept: ID3D12Resource,
    generated: Vec<ID3D12Resource>,
    over: Vec<(ID3D12Resource, DXGI_FORMAT)>,
    made_for: (u32, u32, i32),
    /// Width, height and format of each of the title's planes over it.
    over_for: Vec<(u64, u32, i32)>,
}

/// What a generator's feature is made for: one is made again when any of
/// it changes.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Made {
    generator: Generator,
    /// The pictures' width, height and format.
    picture: (u32, u32, i32),
    render: [u32; 2],
    /// FSR's creation flags ([`crate::fsrfg::flags`]); 0 for DLSS.
    flags: u32,
}

/// A generator's feature: NGX's, or AMD's context.
struct Feature {
    of: Of,
    made_for: Made,
}

enum Of {
    Ngx(NgxFeature),
    Fsr(crate::fsrfg::Context),
    Mvfg(crate::mvfg::Context),
}

/// NGX's feature and the map it is evaluated with.
struct NgxFeature {
    handle: usize,
    params: usize,
}

impl Drop for NgxFeature {
    fn drop(&mut self) {
        let Some(ngx) = crate::dlss::ngx() else { return };
        let _held = crate::dlss::lock();
        // SAFETY: a handle and a map from the core; every list of ours that
        // evaluated the feature has run ([`Presenting::retire`], or waited
        // for when frame generation goes off: [`switch`]).
        unsafe {
            let result = (ngx.release)(self.handle as *mut c_void);
            if !succeeded(result) {
                tracing::warn!(result = format_args!("{result:#x}"), "DLSS frame generation: the feature could not be released");
            }
            (ngx.destroy)(self.params as *mut Params);
        }
    }
}

// SAFETY: two integers that name NGX objects, used under `crate::dlss::lock`.
unsafe impl Send for NgxFeature {}
// SAFETY: as above.
unsafe impl Sync for NgxFeature {}

/// One of our pictures to show.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Generated(usize),
    Kept,
}

/// A late pacer cannot display pictures at deadlines already passed.
/// Keep the newest one due, but never skip the title's own picture.
fn take_due(waiting: &mut VecDeque<(Instant, Shown)>, now: Instant) -> Option<(Shown, u64)> {
    let mut skipped = 0;
    while let Some(&(at, shown)) = waiting.front() {
        if at > now { break; }
        waiting.pop_front();
        if shown == Shown::Kept || waiting.front().is_none_or(|&(next, _)| next > now) {
            return Some((shown, skipped));
        }
        skipped += 1;
    }
    None
}

/// The old paths wait at most a quarter of a frame. At 5x and 6x leave a fraction
/// of the first display slot free, as in LARP's anchor_wait_cap.
fn ready_wait_budget(interval: Duration, pending: u32) -> Duration {
    if pending <= MOST_GENERATED {
        return interval / 4;
    }
    let slot = interval / (pending + 1);
    slot.saturating_sub((slot / 4).min(Duration::from_millis(1)))
}

/// Adapted from larpcity/larp#2577 (owsware and RussianSanta12) for the new rates.
/// Generated(0) was submitted already. At 5x/6x spread the rest over the time left
/// until the original title deadline. A late wakeup is handled by take_due.
fn apply_ready_delay(waiting: &mut VecDeque<(Instant, Shown)>, start: Instant, delay: Duration) {
    let pending = waiting.len() as u32;
    if pending <= MOST_GENERATED {
        for (at, _) in waiting {
            *at += delay;
        }
        return;
    }
    let Some(&(deadline, _)) = waiting.back() else { return };
    let ready = (start + delay).min(deadline);
    let remaining = deadline.saturating_duration_since(ready);
    for (i, (at, _)) in waiting.iter_mut().enumerate() {
        *at = ready + remaining * (i as u32 + 1) / pending;
    }
}

#[cfg(test)]
#[test]
fn high_rates_keep_the_title_deadline_and_skip_expired_outputs() {
    let start = Instant::now();
    let ms = Duration::from_millis;
    let batch = |n: u32| {
        let mut q = VecDeque::new();
        let step = ms(60) / (n + 1);
        for i in 1..n {
            q.push_back((start + step * i, Shown::Generated(i as usize)));
        }
        q.push_back((start + step * n, Shown::Kept));
        q
    };
    for n in 1..=3 {
        let mut q = batch(n);
        let old = q.clone();
        assert_eq!(ready_wait_budget(ms(60), n), ms(15));
        apply_ready_delay(&mut q, start, ms(3));
        for ((at, kind), (before, original)) in q.into_iter().zip(old) {
            assert_eq!(at, before + ms(3));
            assert!(kind == original);
        }
    }
    assert_eq!(ready_wait_budget(ms(6), 5), Duration::from_micros(750));
    for n in [4, 5] {
        let mut q = batch(n);
        let deadline = q.back().unwrap().0;
        let delay = ms(u64::from(n));
        assert_eq!(ready_wait_budget(ms(60), n), ms(60) / (n + 1) - ms(1));
        apply_ready_delay(&mut q, start, delay);
        let step = if n == 4 { ms(11) } else { ms(9) };
        for i in 1..n {
            let due = start + delay + step * i;
            assert_eq!(q.front().unwrap().0, due);
            assert!(take_due(&mut q, due) == Some((Shown::Generated(i as usize), 0)));
        }
        assert_eq!(q.back().unwrap().0, deadline);
        assert!(take_due(&mut q, deadline) == Some((Shown::Kept, 0)));
        assert!(q.is_empty());

        let mut late = batch(n);
        apply_ready_delay(&mut late, start, ms(70));
        assert!(take_due(&mut late, start + ms(70)) == Some((Shown::Kept, u64::from(n - 1))));
        assert!(late.is_empty());
    }
}

#[cfg(test)]
#[test]
fn late_pacer_skips_only_superseded_generated_pictures() {
    let t = Instant::now();
    let at = |ms| t + Duration::from_millis(ms);
    let batch = || VecDeque::from([(at(8), Shown::Generated(1)), (at(16), Shown::Generated(2)), (at(24), Shown::Kept)]);
    let mut q = batch();
    assert!(take_due(&mut q, at(7)).is_none());
    for (ms, want) in [(8, Shown::Generated(1)), (16, Shown::Generated(2)), (24, Shown::Kept)] {
        assert!(take_due(&mut q, at(ms)) == Some((want, 0)));
    }
    let mut q = batch();
    assert!(take_due(&mut q, at(17)) == Some((Shown::Generated(2), 1)));
    assert!(take_due(&mut q, at(24)) == Some((Shown::Kept, 0)));
    let mut q = batch();
    assert!(take_due(&mut q, at(40)) == Some((Shown::Kept, 2)));
    assert!(q.is_empty());
}

#[cfg(test)]
#[test]
fn high_rates_require_a_native_blackwell_offer() {
    use crate::vendor::NVIDIA;
    for reported in 0..=6 {
        let most = native_ngx_count(NVIDIA, 0x2b85, reported);
        assert_eq!(most, reported.clamp(1, 5));
        assert_eq!(most_of(Generator::Dlss, most, 0), most);
        assert_eq!(4.min(most_of(Generator::Dlss, most, 0)), reported.clamp(1, 4));
    }
    for (vendor, id) in [(NVIDIA, 0x2684), (NVIDIA, 0x2204), (NVIDIA, 0), (0, 0x2b85)] {
        assert_eq!(native_ngx_count(vendor, id, 5), 3);
    }
    assert_eq!(native_ngx_count(NVIDIA, 0x2c02, u32::MAX), 5);
    assert_eq!(most_of(Generator::Dlss, 5, 1), 1);
    assert_eq!(most_of(Generator::Dlss, 5, 5), 3);
    assert_eq!(most_of(Generator::Skodar, 5, 0), 3);
    assert_eq!(most_of(Generator::Mvfg, 5, 0), 3);
}

#[cfg(test)]
#[test]
fn counts_are_held_to_what_the_card_generates() {
    // A 6x-capable native model can offer five generated frames on RTX 50.
    assert_eq!(most_of(Generator::Dlss, 3, 0), 3);
    assert_eq!(most_of(Generator::Dlss, 1, 0), 1);
    assert_eq!(most_of(Generator::Dlss, 5, 0), 5);
    // What Streamline said since wins, held to 4x.
    assert_eq!(most_of(Generator::Dlss, 1, 5), MOST_GENERATED);
    assert_eq!(most_of(Generator::Dlss, 3, 1), 1);
    // FSR makes one, whatever was said of DLSS.
    assert_eq!(most_of(Generator::Fsr, FSR_MOST, 5), FSR_MOST);
    // 4x asked (3) of each: RTX 50 4x, RTX 40 2x, FSR 2x.
    for (most, given) in [(3, 3), (1, 1)] {
        assert_eq!(3.min(most_of(Generator::Dlss, most, 0)), given);
    }
    // The fallback is said where something is generated, less than asked.
    assert_eq!(capped_key(Generator::Dlss, 3, 3), 0);
    assert_eq!(capped_key(Generator::Dlss, 1, 1), 0);
    assert_eq!(capped_key(Generator::Dlss, 3, 0), 0);
    let rtx40 = capped_key(Generator::Dlss, 3, 1);
    assert_ne!(rtx40, 0);
    assert_ne!(rtx40, capped_key(Generator::Dlss, 2, 1));
    assert_ne!(rtx40, capped_key(Generator::Fsr, 3, 1));
}

#[cfg(test)]
#[test]
fn generators_by_their_settings_number() {
    // The settings' frame_generator values: 1 dlss, 2 fsr, 3 mvfg.
    for (n, g) in [(1, Generator::Dlss), (2, Generator::Fsr), (3, Generator::Mvfg), (4, Generator::Ditto), (5, Generator::Skodar)] {
        assert_eq!(Generator::ALL[n - 1], g);
        assert_eq!(g.index() + 1, n);
    }
    assert_eq!(crate::mvfg::MOST, MOST_GENERATED);
}

#[cfg(test)]
#[test]
fn dlss_frame_generation_named_where_it_is_not_there_is_automatics() {
    use Generator::*;
    let all = |_: Generator| true;
    let nothing_missing = |_: Generator| false;
    // NGX's DLSS frame generation is not there (RTX 20/30 without the MFG Unlocker, GTX): Streamline
    // refuses Skodar too; FSR's is there.
    let no_dlss = |g: Generator| g != Dlss && g != Skodar;
    let dlss_missing = |g: Generator| g == Dlss || g == Skodar;
    // RTX 40/50, and RTX 20/30 with the MFG Unlocker (NGX says DLSS frame generation is there): as named.
    for (asked, g) in [(0, Dlss), (1, Dlss), (2, Fsr), (3, Mvfg), (4, Ditto), (5, Skodar)] {
        assert_eq!(pick(asked, true, true, all, nothing_missing), g, "DLSS there, {asked}");
    }
    // RTX 20/30 without the unlocker, GTX: DLSS and Skodar named, and Automatic, are FSR's; others as named.
    for (asked, g) in [(0, Fsr), (1, Fsr), (2, Fsr), (3, Mvfg), (4, Ditto), (5, Fsr)] {
        assert_eq!(pick(asked, true, true, no_dlss, dlss_missing), g, "no DLSS, {asked}");
    }
    // RTX 20/30 with the unlocker: NGX says yes, Streamline refuses Skodar (#247): Skodar named is DLSS's.
    let no_skodar = |g: Generator| g != Skodar;
    let skodar_missing = |g: Generator| g == Skodar;
    assert_eq!(pick(5, true, true, no_skodar, skodar_missing), Dlss);
    assert_eq!(pick(0, true, true, no_skodar, skodar_missing), Dlss);
    assert_eq!(pick(1, true, true, no_skodar, skodar_missing), Dlss);
    // Not known yet (before NGX and AMD's runtime are asked), or nothing else there: as named, which says why.
    let none = |_: Generator| false;
    assert_eq!(pick(1, true, true, none, nothing_missing), Dlss);
    assert_eq!(pick(5, true, true, none, nothing_missing), Skodar);
    assert_eq!(pick(1, true, true, none, dlss_missing), Dlss);
    assert_eq!(pick(5, true, true, none, dlss_missing), Skodar);
    // Given up in the run (there, but no longer can): it stays, nothing over Streamline's swap chain.
    assert_eq!(pick(5, true, true, no_skodar, nothing_missing), Skodar);
    // AMD and Intel: FSR.
    assert_eq!(pick(1, false, false, no_dlss, dlss_missing), Fsr);
    assert_eq!(pick(5, false, false, no_dlss, dlss_missing), Fsr);
}

#[cfg(test)]
#[test]
fn dlss_frame_generation_on_rtx_20_30_is_2x_at_most() {
    use Generator::*;
    // The MFG Unlocker's model may say 3x or 4x: an RTX 20/30 card is held to 2x.
    assert_eq!(rtx_20_30(Dlss, 3, true), 1);
    assert_eq!(rtx_20_30(Skodar, 3, true), 1);
    assert_eq!(rtx_20_30(Dlss, 1, true), 1);
    // The other generators keep theirs; RTX 40/50 keep DLSS's.
    assert_eq!(rtx_20_30(Mvfg, 3, true), 3);
    assert_eq!(rtx_20_30(Fsr, 1, true), 1);
    assert_eq!(rtx_20_30(Dlss, 3, false), 3);
}

#[cfg(test)]
#[test]
fn dlss_3x_and_4x_on_rtx_40_are_past_the_card_and_held_only_when_asked() {
    use Generator::*;
    // RTX 40's own DLSS frame generation is 2x: 3x and 4x by DLSS or Skodar are past it (#351).
    assert!(past_card(Dlss, 3, true) && past_card(Skodar, 2, true));
    assert!(!past_card(Dlss, 1, true), "2x is the card's own");
    assert!(!past_card(Mvfg, 3, true) && !past_card(Fsr, 3, true), "other generators");
    assert!(!past_card(Dlss, 3, false), "RTX 50 and others");
    // LARP_FG_UNLOCK_CAP=2 holds them to 2x; off (the default) the unlocked most stays.
    assert_eq!(rtx_40_cap(Dlss, 3, true, true), 1);
    assert_eq!(rtx_40_cap(Skodar, 3, true, true), 1);
    assert_eq!(rtx_40_cap(Dlss, 3, true, false), 3);
    assert_eq!(rtx_40_cap(Mvfg, 3, true, true), 3);
    assert_eq!(rtx_40_cap(Dlss, 3, false, true), 3);
    assert_eq!(rtx_40_cap(Dlss, 1, true, true), 1);
}

#[cfg(test)]
#[test]
fn swap_chain_has_a_buffer_for_each_shown_picture() {
    // 2x (and no frame generation): the two buffers as before.
    assert_eq!(buffers_for(0), 2);
    assert_eq!(buffers_for(1), 2);
    // 3x and 4x: the frames shown per frame of the title, and one more.
    assert_eq!(buffers_for(2), 4);
    assert_eq!(buffers_for(3), 5);
    assert_eq!(dlss_buffers(5, 0), 5);
    assert_eq!(dlss_buffers(5, 3), 5);
    assert_eq!(dlss_buffers(5, 4), 6);
    assert_eq!(dlss_buffers(5, 5), 7);
    assert_eq!(dlss_buffers(4, 5), 6);
    assert_eq!(dlss_buffers(1, 5), 2);
}

#[cfg(test)]
#[test]
fn swap_buffers_switch_is_held_to_two_to_four() {
    assert_eq!(at_least_buffers(None), 0);
    assert_eq!(at_least_buffers(Some("")), 0);
    assert_eq!(at_least_buffers(Some(" 3 ")), 3);
    assert_eq!(at_least_buffers(Some("1")), 2);
    assert_eq!(at_least_buffers(Some("9")), 4);
    assert_eq!(at_least_buffers(Some("lots")), 0);
}

/// Everything the presenting side has, under one lock: the thread that
/// presents the title's frames and [`pacer`] take turns.
struct Presenting {
    swap_chain: IDXGISwapChain3,
    output: Option<output::Link>,
    schedule: cadence::Schedule,
    sets: [Option<Arc<Pictures>>; cadence::SETS],
    /// The size and format of the swap chain's buffers.
    window: ([u32; 2], DXGI_FORMAT),
    fence: ID3D12Fence,
    /// The value last signalled behind a list of ours.
    sent: u64,
    lists: Vec<OwnList>,
    pictures: Option<Arc<Pictures>>,
    feature: Option<Arc<Feature>>,
    /// What a feature that could not be made was asked for: not asked again.
    refused: Option<Made>,
    /// Things lists of ours name, each until our fence passes its value.
    retiring: Vec<(u64, Box<dyn std::any::Any + Send>)>,
    /// The pictures still to show of the title's last frame, with their times.
    waiting: VecDeque<(Instant, Shown)>,
    /// The title's last present, and the time between its presents.
    last: Option<Instant>,
    interval: Duration,
    /// The last frame's camera, if the frame before this one was generated to.
    earlier: Option<View>,
    /// The next evaluation starts anew: the frame before it was not given
    /// to the feature.
    anew: bool,
    /// The time between the title's last two presents.
    step: Duration,
    failures: u32,
    /// The first generated picture of the title's last frame, until the card
    /// has made it: our fence's value behind it, and the title's present.
    /// The pictures that wait are shown at their steps from when it is made
    /// ([`pacer`]), not from the present: it is shown the moment it is made,
    /// a generation's time after the present, and the title's own picture,
    /// ready long before its time, would otherwise follow it by that much
    /// less than a step (short and long steps in turn).
    anchor: Option<(u64, Instant)>,
}

// SAFETY: host objects that are free-threaded (a swap chain, a fence, lists
// used by whoever holds the lock) and plain values.
unsafe impl Send for Presenting {}

static PRESENTING: Mutex<Option<Presenting>> = Mutex::new(None);

/// Told when [`Presenting::waiting`] gains a picture.
static WAITING: Condvar = Condvar::new();

impl Presenting {
    fn new(host: &Host, swap_chain: &IDXGISwapChain3, window: ([u32; 2], DXGI_FORMAT)) -> Option<Presenting> {
        // SAFETY: plain object creation.
        let fence = unsafe { host.device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) }.ok()?;
        Some(Presenting {
            swap_chain: swap_chain.clone(),
            output: None,
            schedule: cadence::Schedule::default(),
            sets: Default::default(),
            window,
            fence,
            sent: 0,
            lists: Vec::new(),
            pictures: None,
            feature: None,
            refused: None,
            retiring: Vec::new(),
            waiting: VecDeque::new(),
            last: None,
            interval: Duration::from_micros(33_333),
            earlier: None,
            anew: true,
            step: Duration::from_micros(33_333),
            failures: 0,
            anchor: None,
        })
    }

    /// Records with `record` into a list of ours whose last run has
    /// finished (a new one if none has), runs it on the graphics queue and
    /// signals our fence behind it. False if there was no list or it did
    /// not run.
    fn run(&mut self, host: &Host, record: impl FnOnce(&ID3D12GraphicsCommandList)) -> bool {
        // SAFETY: our fence.
        let finished = unsafe { self.fence.GetCompletedValue() };
        self.retiring.retain(|(value, _)| *value > finished);
        let index = match self.lists.iter().position(|l| l.sent <= finished) {
            Some(i) => i,
            None => {
                // SAFETY: plain object creation.
                let made = unsafe {
                    (|| -> windows::core::Result<OwnList> {
                        let allocator: ID3D12CommandAllocator = host.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                        let list: ID3D12GraphicsCommandList =
                            host.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
                        list.Close()?;
                        Ok(OwnList { allocator, list, sent: 0 })
                    })()
                };
                match made {
                    Ok(list) => {
                        self.lists.push(list);
                        self.lists.len() - 1
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "frame generation: no host list");
                        return false;
                    }
                }
            }
        };
        let own = &mut self.lists[index];
        // SAFETY: the list's last run has finished; `record` records into
        // an open list; the list is closed before it runs.
        let ran = unsafe {
            (|| -> windows::core::Result<()> {
                own.allocator.Reset()?;
                own.list.Reset(&own.allocator, None)?;
                record(&own.list);
                own.list.Close()?;
                host.run_own(&own.list, &self.fence, self.sent + 1)
            })()
        };
        match ran {
            Ok(()) => {
                self.sent += 1;
                own.sent = self.sent;
                true
            }
            Err(e) => {
                tracing::warn!(error = %e, "frame generation: a list of ours did not run");
                false
            }
        }
    }

    /// Keeps `thing` until the list of ours run last has finished.
    fn retire(&mut self, thing: Box<dyn std::any::Any + Send>) {
        self.retiring.push((self.sent, thing));
    }

    /// Shows one of our pictures: put into the swap chain's buffer on a
    /// list of ours, with the planes over it, then presented.
    fn show(&mut self, host: &Host, shown: Shown) {
        let Some(pictures) = self.pictures.clone() else { return };
        self.show_picture(host, &pictures, shown, self.sent, 0);
    }

    fn show_picture(&mut self, host: &Host, pictures: &Arc<Pictures>, shown: Shown, ready: u64, slot: usize) -> bool {
        let source = match shown {
            Shown::Kept => &pictures.kept,
            Shown::Generated(i) => &pictures.generated[i],
        };
        // SAFETY: our swap chain.
        let back = unsafe {
            let index = self.swap_chain.GetCurrentBackBufferIndex();
            self.swap_chain.GetBuffer::<ID3D12Resource>(index)
        };
        let Ok(back) = back else { return false };
        let (size, format) = self.window;
        // Copied where it has the window's size, drawn stretched where not.
        let whole = [pictures.made_for.0, pictures.made_for.1] == size
            && !crate::planes::exposure_active()
            && crate::planes::aspect_viewport(size).is_none();
        let record = |list: &ID3D12GraphicsCommandList| {
            let mut panel = None;
            let mut state = D3D12_RESOURCE_STATE_PRESENT;
            let to = |state: &mut D3D12_RESOURCE_STATES, next: D3D12_RESOURCE_STATES| {
                if *state != next {
                    // SAFETY: an open list of ours and the swap chain's
                    // current buffer, in the state the list left it in.
                    unsafe { list.ResourceBarrier(&[transition(&back, *state, next)]) };
                    *state = next;
                }
            };
            // SAFETY: an open list of ours, the swap chain's current buffer
            // and textures of ours in their states of rest.
            unsafe {
                if whole {
                    to(&mut state, D3D12_RESOURCE_STATE_COPY_DEST);
                    list.CopyResource(&back, source);
                }
                if !whole || !pictures.over.is_empty() {
                    to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                    let base = (source, DXGI_FORMAT(pictures.made_for.2));
                    let one = match pictures.over.as_slice() {
                        [(plane, viewed)] => Some((plane, *viewed)),
                        _ => None,
                    };
                    if whole || !one.is_some_and(|p| crate::planes::fused(host, list, &back, size, format, base, p)) {
                        if !whole {
                            crate::planes::record(host, list, &back, size, format, base.0, base.1, false);
                        }
                        for (plane, viewed) in &pictures.over {
                            crate::planes::record(host, list, &back, size, format, plane, *viewed, true);
                        }
                    }
                }
                if crate::overlay::shown() {
                    to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                    panel = crate::overlay::record(host, list, &back, format, size[0], size[1]);
                }
                to(&mut state, D3D12_RESOURCE_STATE_PRESENT);
            }
            panel
        };
        let ran = if let Some(output) = &self.output {
            held(output).submit(&self.fence, ready, slot, |list| (pictures.clone(), record(list)))
                .inspect_err(|e| tracing::warn!(error = %e, "FG: submitting a display picture failed")).is_ok()
        } else {
            let mut panel = None;
            let ran = self.run(host, |list| { panel = record(list); });
            if let Some(panel) = panel { self.retire(Box::new(panel)); }
            ran
        };
        ran && self.present()
    }

    fn send_scheduled(&mut self, host: &Host, pic: cadence::Picture, forced: bool) {
        if pic.skipped != 0 { dropped(pic.skipped); }
        let pictures = self.sets[pic.slot].as_ref().expect("a pending batch owns its picture set").clone();
        let ok = self.show_picture(host, &pictures, pic.shown, pic.fence, pic.slot);
        self.schedule.sent(Instant::now(), pic, ok, forced);
    }

    fn finish_oldest(&mut self, host: &Host) {
        if let Some(pic) = self.schedule.finish_oldest() {
            LATE.fetch_add(1, Relaxed);
            self.send_scheduled(host, pic, true);
        }
    }

    fn present(&self) -> bool {
        let _zone = larp_tracy::zone!("frame generation: swap chain Present");
        // The frame cap (`crate::framecap`): each picture is a present here.
        crate::framecap::pace(false, false);
        // SAFETY: our swap chain, whose current buffer a list on the queue writes.
        let result = unsafe { self.swap_chain.Present(0, crate::host::present_flags()) };
        crate::host::presented(result);
        PRESENTED.fetch_add(1, Relaxed);
        PRESENTS_RUN.fetch_add(1, Relaxed);
        result.0 == 0
    }

    /// The title's next frame is here: of what still waits, the generated
    /// pictures are let go and the title's own picture is shown now.
    fn catch_up(&mut self, host: &Host) {
        while !self.schedule.is_empty() { self.finish_oldest(host); }
        self.schedule.reset_timing();
        self.anchor = None;
        let waiting = std::mem::take(&mut self.waiting);
        for (_, shown) in waiting {
            match shown {
                Shown::Generated(_) => {
                    dropped(1);
                }
                Shown::Kept => {
                    LATE.fetch_add(1, Relaxed);
                    self.show(host, Shown::Kept);
                }
            }
        }
    }

    /// Waits until every list of ours has run (bounded: a removed device
    /// never signals).
    fn wait(&self) -> bool {
        let until = Instant::now() + Duration::from_secs(2);
        // SAFETY: our fence.
        while unsafe { self.fence.GetCompletedValue() } < self.sent && Instant::now() < until {
            std::thread::sleep(Duration::from_micros(200));
        }
        // SAFETY: the same live fence. A timeout is not evidence of completion.
        unsafe { self.fence.GetCompletedValue() >= self.sent }
    }

    /// Our pictures for a frame of this size and format, with `count`
    /// generated ones, and our copies for the planes `over` it.
    fn pictures_for(&mut self, size: [u32; 2], format: DXGI_FORMAT, count: usize, over: &[Over]) -> Option<Arc<Pictures>> {
        let key = (size[0], size[1], format.0);
        let (over_descs, over_for): (Vec<_>, Vec<_>) = over.iter().map(|plane| describe(&plane.0.texture)).unzip();
        if let Some(p) =
            self.pictures.as_ref().filter(|p| p.made_for == key && p.generated.len() == count && p.over_for == over_for)
        {
            return Some(p.clone());
        }
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(size[0]),
            Height: size[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let kept = texture(&desc, PICTURE_REST)?;
        let generated = (0..count).map(|_| texture(&desc, PICTURE_REST)).collect::<Option<Vec<_>>>()?;
        // As the title's, less what only its own use needs: a copy is
        // written by copies and read by the draw.
        let over = over_descs
            .into_iter()
            .zip(over)
            .map(|(mut desc, plane)| {
                desc.Alignment = 0;
                desc.Flags = D3D12_RESOURCE_FLAG_NONE;
                Some((texture(&desc, OVER_REST)?, plane.1))
            })
            .collect::<Option<Vec<_>>>()?;
        let made = Arc::new(Pictures { kept, generated, over, made_for: key, over_for });
        if let Some(old) = self.pictures.replace(made.clone()) {
            self.retire(Box::new(old));
        }
        Some(made)
    }
}

/// Makes the feature `made` names (NGX's on `list`).
fn make_feature(list: &ID3D12GraphicsCommandList, made: Made) -> Option<Feature> {
    let _zone = larp_tracy::zone!("frame generation: make the feature");
    let (picture, render) = (made.picture, made.render);
    // (What the feature takes of the card is in no pool of the account:
    // the system's figures around its making say it.)
    let memory = |when| {
        if let Some(host) = crate::host::host() {
            host.log_video_memory(when);
        }
    };
    memory("right before the frame generation feature is made");
    let of = match made.generator {
        // Streamline makes its own: never asked here.
        Generator::Skodar => None,
        Generator::Dlss => make_ngx(list, picture, render).map(Of::Ngx),
        generator @ (Generator::Fsr | Generator::Ditto) => match crate::fsrfg::Context::make(
            generator.library(),
            [picture.0, picture.1],
            DXGI_FORMAT(picture.2),
            render,
            made.flags,
        ) {
            Ok(context) => Some(Of::Fsr(context)),
            Err(why) => {
                tracing::error!(
                    picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                    render = format_args!("{}x{}", render[0], render[1]),
                    flags = format_args!("{:#x}", made.flags),
                    "{} frame generation: {why}; the title's frames are presented as they are",
                    generator.name()
                );
                None
            }
        },
        Generator::Mvfg => match crate::mvfg::Context::make([picture.0, picture.1], DXGI_FORMAT(picture.2), render) {
            Ok(context) => Some(Of::Mvfg(context)),
            Err(why) => {
                tracing::error!(
                    picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                    render = format_args!("{}x{}", render[0], render[1]),
                    "MVFG frame generation: {why}; the title's frames are presented as they are"
                );
                None
            }
        },
    };
    memory("right after the frame generation feature is made");
    crate::hitch::note("frame generation feature made", None);
    let of = of?;
    FEATURES.fetch_add(1, Relaxed);
    match &of {
        Of::Ngx(_) => tracing::info!(
            picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
            render = format_args!("{}x{}", render[0], render[1]),
            generated_each = generated_each(),
            "DLSS frame generation: feature made (NGX)"
        ),
        Of::Fsr(context) => {
            if made.generator == Generator::Fsr {
                *held(&FSR_RUNS) = Some(context.provider.clone());
            }
            tracing::info!(
                picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
                render = format_args!("{}x{}", render[0], render[1]),
                flags = format_args!("{:#x}", made.flags),
                version = %context.provider,
                card_memory_mb = context.memory / (1 << 20),
                "{} frame generation: context made",
                made.generator.name()
            );
        }
        Of::Mvfg(context) => tracing::info!(
            picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
            render = format_args!("{}x{}", render[0], render[1]),
            card_memory_mb = context.memory / (1 << 20),
            generated_each = generated_each(),
            "MVFG frame generation: context made"
        ),
    }
    Some(Feature { of, made_for: made })
}

/// Makes NGX's feature on `list` for pictures of `picture` and inputs of
/// `render`.
fn make_ngx(list: &ID3D12GraphicsCommandList, picture: (u32, u32, i32), render: [u32; 2]) -> Option<NgxFeature> {
    let ngx = crate::dlss::ngx()?;
    let _held = crate::dlss::lock();
    let mut params = std::ptr::null_mut();
    // SAFETY: the export; it writes the map's pointer.
    let result = unsafe { (ngx.allocate)(&mut params) };
    if !succeeded(result) || params.is_null() {
        tracing::error!(result = format_args!("{result:#x}"), "DLSS frame generation: no parameter map");
        return None;
    }
    let map = Map { params, layout: ngx.layout };
    map.set_u32(c"CreationNodeMask", 1);
    map.set_u32(c"VisibilityNodeMask", 1);
    map.set_u32(c"Width", picture.0);
    map.set_u32(c"Height", picture.1);
    map.set_u32(c"DLSSG.BackbufferFormat", picture.2 as u32);
    map.set_u32(c"DLSSG.InternalWidth", render[0]);
    map.set_u32(c"DLSSG.InternalHeight", render[1]);
    map.set_u32(c"DLSSG.DynamicResolution", 0);
    let mut handle = std::ptr::null_mut();
    // SAFETY: an open list of ours, a map of the core's and its out pointer.
    let result = unsafe { (ngx.create)(list.as_raw(), NGX_FEATURE_FRAME_GENERATION, params, &mut handle) };
    if !succeeded(result) || handle.is_null() {
        // SAFETY: a map from `allocate`.
        unsafe { (ngx.destroy)(params) };
        tracing::error!(
            result = format_args!("{result:#x}"),
            picture = format_args!("{}x{} format {}", picture.0, picture.1, picture.2),
            render = format_args!("{}x{}", render[0], render[1]),
            "DLSS frame generation: the feature could not be made; the title's frames are presented as they are"
        );
        return None;
    }
    Some(NgxFeature { handle: handle as usize, params: params as usize })
}

/// What one of NGX's evaluations is told, besides its index.
struct Evaluation<'a> {
    feature: &'a NgxFeature,
    pictures: &'a Pictures,
    inputs: &'a Inputs,
    view: &'a View,
    clip_to_earlier: [[f32; 4]; 4],
    earlier_to_clip: [[f32; 4]; 4],
    reset: bool,
    count: u32,
    /// The colour without the interface (`crate::hudless`), read as
    /// `DLSSG.HUDLess`; none: the input stays empty.
    hudless: Option<&'a ID3D12Resource>,
}

/// Evaluates NGX's generated frame `index` (from 1 to the count: with more
/// than one, multi frame generation) on `list`; the result code.
fn evaluate(list: &ID3D12GraphicsCommandList, e: &Evaluation, index: u32) -> u32 {
    let Some(ngx) = crate::dlss::ngx() else { return 0xBAD0_0000 };
    let map = Map { params: e.feature.params as *mut Params, layout: ngx.layout };
    let (inputs, view) = (e.inputs, e.view);
    let to_clip = single(&view.to_clip);
    let from_clip = single(&view.from_clip);
    let identity = single(&[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
    let [right, up, forward, at] = view.axes();
    let (width, height) = (inputs.render[0].max(1) as f32, inputs.render[1].max(1) as f32);
    let scale = |v: f32| if v == 0.0 { 1.0 } else { v };
    let matrix = |m: &[[f32; 4]; 4]| m.as_ptr().cast_mut().cast::<c_void>();
    let _held = crate::dlss::lock();
    map.set_resource(c"DLSSG.Backbuffer", e.pictures.kept.as_raw());
    map.set_resource(c"DLSSG.MVecs", inputs.copies.vectors.as_raw());
    map.set_resource(c"DLSSG.Depth", inputs.copies.depth.as_raw());
    map.set_resource(c"DLSSG.HUDLess", e.hudless.map_or(std::ptr::null_mut(), |t| t.as_raw()));
    map.set_resource(c"DLSSG.UI", std::ptr::null_mut());
    map.set_resource(c"DLSSG.UIAlpha", std::ptr::null_mut());
    map.set_resource(c"DLSSG.BidirectionalDistortionField", std::ptr::null_mut());
    map.set_resource(c"DLSSG.OutputInterpolated", e.pictures.generated[index as usize - 1].as_raw());
    map.set_resource(c"DLSSG.OutputReal", std::ptr::null_mut());
    map.set_resource(c"DLSSG.OutputDisableInterpolation", std::ptr::null_mut());
    map.set_u32(c"DLSSG.MultiFrameCount", e.count);
    map.set_u32(c"DLSSG.MultiFrameIndex", index);
    map.set_pointer(c"DLSSG.CameraViewToClip", matrix(&to_clip));
    map.set_pointer(c"DLSSG.ClipToCameraView", matrix(&from_clip));
    map.set_pointer(c"DLSSG.ClipToLensClip", matrix(&identity));
    map.set_pointer(c"DLSSG.ClipToPrevClip", matrix(&e.clip_to_earlier));
    map.set_pointer(c"DLSSG.PrevClipToClip", matrix(&e.earlier_to_clip));
    // The upscaler's jitter is in render pixels; in clip space as the title
    // gives it to its shaders: twice it, with y down, over the size.
    map.set_f32(c"DLSSG.JitterOffsetX", 2.0 * inputs.jitter[0] / width);
    map.set_f32(c"DLSSG.JitterOffsetY", -2.0 * inputs.jitter[1] / height);
    map.set_f32(c"DLSSG.MvecScaleX", scale(inputs.vectors_scale[0]));
    map.set_f32(c"DLSSG.MvecScaleY", scale(inputs.vectors_scale[1]));
    map.set_f32(c"DLSSG.CameraPinholeOffsetX", 0.0);
    map.set_f32(c"DLSSG.CameraPinholeOffsetY", 0.0);
    for (names, v) in [
        ([c"DLSSG.CameraPosX", c"DLSSG.CameraPosY", c"DLSSG.CameraPosZ"], at),
        ([c"DLSSG.CameraUpX", c"DLSSG.CameraUpY", c"DLSSG.CameraUpZ"], up),
        ([c"DLSSG.CameraRightX", c"DLSSG.CameraRightY", c"DLSSG.CameraRightZ"], right),
        ([c"DLSSG.CameraFwdX", c"DLSSG.CameraFwdY", c"DLSSG.CameraFwdZ"], forward),
    ] {
        for (name, value) in names.into_iter().zip(v) {
            map.set_f32(name, value);
        }
    }
    map.set_f32(c"DLSSG.CameraNear", view.near);
    map.set_f32(c"DLSSG.CameraFar", view.far);
    map.set_f32(c"DLSSG.CameraFOV", view.fov);
    map.set_f32(c"DLSSG.CameraAspectRatio", view.aspect);
    map.set_u32(
        c"DLSSG.ColorBuffersHDR",
        u32::from(color_buffers_hdr(e.pictures.made_for.2, crate::hdr::hdr_active())),
    );
    map.set_u32(c"DLSSG.DepthInverted", u32::from(inputs.depth_inverted));
    map.set_u32(c"DLSSG.CameraMotionIncluded", u32::from(slfg_flag(SLFG_CAMERA, 1)));
    map.set_u32(c"DLSSG.Reset", u32::from(e.reset && index == 1));
    map.set_u32(c"DLSSG.NotRenderingGameFrames", 0);
    map.set_u32(c"DLSSG.OrthoProjection", 0);
    map.set_u32(c"DLSSG.MvecDilated", u32::from(slfg_flag(SLFG_DILATED, 0)));
    map.set_u32(c"DLSSG.MvecJittered", u32::from(slfg_flag(SLFG_JITTERED, u8::from(inputs.vectors_jittered))));
    map.set_u32(c"DLSSG.MenuDetectionEnabled", 0);
    // The title's textures may be larger than the part a frame uses.
    for (base, size, used) in [
        ([c"DLSSG.MVecsSubrectBaseX", c"DLSSG.MVecsSubrectBaseY"], [c"DLSSG.MVecsSubrectWidth", c"DLSSG.MVecsSubrectHeight"], inputs.vectors_size),
        ([c"DLSSG.DepthSubrectBaseX", c"DLSSG.DepthSubrectBaseY"], [c"DLSSG.DepthSubrectWidth", c"DLSSG.DepthSubrectHeight"], inputs.render),
    ] {
        map.set_u32(base[0], 0);
        map.set_u32(base[1], 0);
        map.set_u32(size[0], used[0]);
        map.set_u32(size[1], used[1]);
    }
    // SAFETY: an open list of ours, a live feature and its map; the
    // matrices the map points to live until the call returns.
    unsafe { (ngx.evaluate)(list.as_raw(), e.feature.handle as *const c_void, map.params, std::ptr::null()) }
}

/// A plane the title lays over its picture (a title texture's host copy)
/// and the format it is read in.
pub(crate) type Over<'a> = (&'a crate::resource::HostTexture, DXGI_FORMAT);

/// `generator` goes off at the title's next present ([`switch`]) and stays
/// off: what failed would fail again.
fn give_up(generator: Generator, why: std::fmt::Arguments) {
    if GAVE_UP[generator.index()].set(why.to_string()).is_ok() {
        let after = if ASKED_GENERATOR.load(Relaxed) == 0 {
            "the other generator takes over where it can"
        } else {
            "the title's frames are presented as they are"
        };
        tracing::error!("{} frame generation is off for the rest of the run: {why}; {after}", generator.name());
    }
}

/// Inputs gathered so far are let go: no present takes them.
fn forget_inputs() {
    held(&PENDING).clear();
    PENDING_ANY.store(false, Relaxed);
    *held(&SUBMITTED) = None;
    let mut copies = held(&COPIES);
    copies.sets.clear();
    copies.next = 0;
}

/// Takes up `wanted`, the generator and count asked for, at this present
/// of the title's where they are not the ones in use (the module's comment
/// says what each change does); the count in use after.
fn switch(
    presenting: &mut Option<Presenting>,
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    window: ([u32; 2], DXGI_FORMAT),
    (generator, wanted): (Generator, u32),
) -> u32 {
    let current = generated_each();
    if wanted == current && (wanted == 0 || running() == Some(generator)) {
        return current;
    }
    if wanted == 0 {
        if let Some(p) = presenting.as_mut() {
            // The last frame's own picture before the caller presents this
            // one; then nothing of ours runs when all of it is released.
            p.catch_up(host);
            if !p.wait() { return 0; }
        }
        *presenting = None;
        forget_inputs();
        GENERATED_EACH.store(0, Relaxed);
        RUNNING.store(0, Relaxed);
        tracing::info!("frame generation: off; the title's frames are presented as they are");
        return 0;
    }
    match presenting {
        Some(p) => {
            p.anew = true;
            p.earlier = None;
            p.failures = 0;
        }
        None => {
            // Of frames before it was on, and maybe of one long before.
            forget_inputs();
            let Some(made) = Presenting::new(host, swap_chain, window) else {
                give_up(generator, format_args!("no fence"));
                return 0;
            };
            *presenting = Some(made);
            static PACER: Once = Once::new();
            PACER.call_once(|| {
                let _ = std::thread::Builder::new().name("larp-frame-pacer".into()).spawn(pacer);
            });
        }
    }
    GENERATED_EACH.store(wanted, Relaxed);
    RUNNING.store(generator.index() as u32 + 1, Relaxed);
    *held(&LAYER_REARM) = crate::fgresume::Rearm::new();
    tracing::info!(
        generated_each = wanted,
        "{} frame generation: on, {wanted} generated to each frame of the title ({}x)",
        generator.name(),
        wanted + 1
    );
    warn_past_card(generator, wanted);
    wanted
}

/// The title presents `shown` (a title texture's host copy of `size`)
/// with the planes `over` it, in a window of `window`; `format` is the
/// swap chain's, which fits `shown`. True: its picture is shown by us,
/// after the frames generated before it. False: the caller presents it as
/// it always did (`plain`: it has to, the frame is read back at once), and
/// nothing of ours waits to be shown.
#[allow(clippy::too_many_arguments)] // the present's state, passed as the host has it
pub(crate) fn present(
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    output: Option<&output::Link>,
    shown: &crate::resource::HostTexture,
    over: &[Over],
    size: [u32; 2],
    window: [u32; 2],
    format: DXGI_FORMAT,
    plain: bool,
) -> bool {
    // The frame's colour without the interface: this present's texture joins the
    // ring of textures the title presents, and the first copy submitted for it
    // since its last present, if any, is it (`crate::hudless`). Consumed
    // here whether or not this frame is generated: a copy of an earlier
    // frame's composite is never taken for a later one's.
    let hudless = crate::hudless::presented(&shown.texture);
    let target = wanted();
    say_capped(target);
    // Skodar: Streamline's swap chain makes, shows and paces the frames at
    // the caller's own present.
    if target.0 == Generator::Skodar {
        if SL_EACH.load(Relaxed) != 0 {
            streamline_off();
        }
        return present_skodar(host, swap_chain, (shown, over, hudless), window, format, plain, target);
    }
    if running() == Some(Generator::Skodar) {
        // Away from Skodar: its generation off, another may take over.
        crate::skodar::present(crate::reflex::presenting_frame(), None, window, swap_chain_buffers(), 0);
        *held(&SKODAR_EARLIER) = None;
        GENERATED_EACH.store(0, Relaxed);
        RUNNING.store(0, Relaxed);
        tracing::info!("Skodar frame generation: off");
    }
    // DLSS through Streamline: it generates, presents and paces.
    if target.0 == Generator::Dlss && crate::streamline::active() {
        {
            // The layer's own generation goes off first.
            let mut presenting = held(&PRESENTING);
            if presenting.is_some() {
                switch(&mut presenting, host, swap_chain, (window, format), (Generator::Fsr, 0));
            }
        }
        return streamline_frame(host, swap_chain, shown, over, size, window, format, plain, target.1);
    }
    // NGX's DLSS or FSR, shown by the layer; Streamline's goes off first.
    if SL_EACH.load(Relaxed) != 0 {
        streamline_off();
    }
    if target.1 == 0 && generated_each() == 0 {
        // Off, and nothing of ours is left.
        return false;
    }
    let mut presenting = held(&PRESENTING);
    let _zone = larp_tracy::zone!("frame generation: present");
    let each = switch(&mut presenting, host, swap_chain, (window, format), target);
    if each == 0 {
        return false;
    }
    let generator = target.0;
    let Some(p) = presenting.as_mut() else { return false };
    if p.swap_chain != *swap_chain {
        p.swap_chain = swap_chain.clone();
    }
    p.output = output.cloned();
    let paced = output.is_some() && generator == Generator::Dlss && each > MOST_GENERATED;
    // Cross a mode boundary in order. During continuous high-rate operation,
    // only ring exhaustion, never a new CPU frame alone, forces a handoff.
    if !paced || p.anew {
        p.catch_up(host);
        if !paced {
            p.sets = Default::default();
            p.schedule = cadence::Schedule::default();
        }
    } else if p.schedule.full() {
        p.finish_oldest(host);
    }
    p.window = (window, format);
    TITLE_FRAMES.fetch_add(1, Relaxed);
    FRAMES_RUN.fetch_add(1, Relaxed);
    let now = Instant::now();
    if let Some(last) = p.last.replace(now) {
        p.step = now.duration_since(last);
        // Half the last step and half the one before: one long frame does
        // not double the next frame's steps.
        if crate::perf_flags::fg_pace_smooth() {
            // A quarter of the last step: one hitch moves the steps less (SomeRandomGame).
            let step = p.step.clamp(Duration::from_millis(8), Duration::from_millis(67));
            p.interval = (p.interval * 3 + step) / 4;
        } else {
            let step = p.step.clamp(Duration::from_millis(4), Duration::from_millis(100));
            p.interval = (p.interval + step) / 2;
        }
    }
    let inputs = held(&SUBMITTED).take();
    // Why this frame is presented as it is, if it is.
    let aside = |p: &mut Presenting, counter: &AtomicU64| {
        if !p.schedule.is_empty() { p.catch_up(host); }
        counter.fetch_add(1, Relaxed);
        p.anew = true;
        p.earlier = None;
        false
    };
    if plain {
        return aside(p, &STEPPED_ASIDE);
    }
    let Some(inputs) = inputs else {
        layer_saw(p, generator, false, None);
        return aside(p, &NO_INPUTS);
    };
    let Some(view) = inputs.camera.as_ref().and_then(|camera| View::of(camera, inputs.planes, inputs.fov, inputs.depth_inverted)) else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                camera = ?inputs.camera,
                planes = ?inputs.planes,
                fov = inputs.fov,
                "frame generation: the title's viewport record is not the camera of its upscaler dispatch (no \
                 record, axes not of length one and at right angles, or other planes or field of view); such frames \
                 are presented as they are (said once; counted)"
            );
        }
        return aside(p, &NO_CAMERA);
    };
    {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::debug!(
                camera = ?inputs.camera,
                render = format_args!("{}x{}", inputs.render[0], inputs.render[1]),
                motion_vectors = format_args!("{}x{} scale {} {}", inputs.vectors_size[0], inputs.vectors_size[1], inputs.vectors_scale[0], inputs.vectors_scale[1]),
                jitter = format_args!("{} {}", inputs.jitter[0], inputs.jitter[1]),
                depth_inverted = inputs.depth_inverted,
                picture = format_args!("{}x{} format {}", size[0], size[1], format.0),
                window = format_args!("{}x{}", window[0], window[1]),
                planes_over = over.len(),
                "frame generation: the first frame with inputs"
            );
        }
    }
    let failed = &FAILED[generator.index()];
    let picture = (size[0], size[1], format.0);
    let wanted = Made {
        generator,
        picture,
        render: inputs.render,
        flags: match generator {
            Generator::Dlss | Generator::Mvfg | Generator::Skodar => 0,
            Generator::Fsr | Generator::Ditto => {
                crate::fsrfg::flags(inputs.depth_inverted, inputs.vectors_jittered, inputs.vectors_at_output, format)
            }
        },
    };
    if p.refused == Some(wanted) {
        layer_saw(p, generator, true, Some(false));
        return aside(p, failed);
    }
    let slot = if paced { p.schedule.slot() } else { 0 };
    if let Some(link) = output {
        // Drop the queue lock before a fallback can call catch_up.
        let dependency = held(link).before_write(slot);
        if let Err(e) = dependency {
            tracing::warn!(error = %e, "FG: display still owns the picture set");
            return aside(p, failed);
        }
    }
    if paced { p.pictures = p.sets[slot].take(); }
    let Some(pictures) = p.pictures_for(size, format, each as usize, over) else {
        give_up(generator, format_args!("no textures for the generated frames"));
        return aside(p, failed);
    };
    let reset = p.anew || inputs.reset || p.earlier.is_none();
    let earlier = p.earlier.unwrap_or(view);
    let mut feature = p.feature.clone().filter(|f| f.made_for == wanted);
    let mut made = None;
    // Why the generation failed, if it did.
    let mut failure: Option<String> = None;
    let swap_chain = p.swap_chain.as_raw();
    let mut frame_ms = p.step.as_secs_f32() * 1000.0;
    if crate::perf_flags::fg_pace_smooth() {
        frame_ms = frame_ms.clamp(4.0, 100.0);
    }
    // The colour without the interface is only wanted where the interface is no
    // plane of the present ([`crate::hudless`]).
    let hudless = if over.is_empty() { hudless } else { None };
    let ran = p.run(host, |list| {
        if feature.is_none() {
            made = Some(make_feature(list, wanted).map(Arc::new));
            feature = made.clone().flatten();
        }
        // SAFETY: an open list of ours; the title's textures, read where
        // the layouts they have hold a copy's read or bracketed to where
        // one does (`crate::barriers::bracket`); our pictures and copies in
        // their states of rest, which they are left in.
        unsafe {
            let (mut read, mut unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_COPY_SOURCE);
            for plane in over {
                let (there, from) = crate::barriers::bracket(plane.0, crate::barriers::ACCESS_COPY_SOURCE);
                read.extend(there);
                unread.extend(from);
            }
            crate::barriers::record_textures(list, &read);
            list.ResourceBarrier(&[transition(&pictures.kept, PICTURE_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
            list.CopyResource(&pictures.kept, &shown.texture);
            for ((ours, _), plane) in pictures.over.iter().zip(over) {
                list.ResourceBarrier(&[transition(ours, OVER_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
                list.CopyResource(ours, &plane.0.texture);
                list.ResourceBarrier(&[transition(ours, D3D12_RESOURCE_STATE_COPY_DEST, OVER_REST)]);
            }
            crate::barriers::record_textures(list, &unread);
            list.ResourceBarrier(&[transition(
                &pictures.kept,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            )]);
            if let Some(feature) = &feature {
                let to_write: Vec<_> = pictures
                    .generated
                    .iter()
                    .map(|g| transition(g, PICTURE_REST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS))
                    .collect();
                list.ResourceBarrier(&to_write);
                // The colour without the interface, read by the evaluation
                // (ours, a copy's destination at rest).
                if let Some(hudless) = &hudless {
                    list.ResourceBarrier(&[transition(
                        hudless,
                        D3D12_RESOURCE_STATE_COPY_DEST,
                        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    )]);
                }
                match &feature.of {
                    Of::Ngx(ngx) => {
                        let evaluation = Evaluation {
                            feature: ngx,
                            pictures: &pictures,
                            inputs: &inputs,
                            view: &view,
                            clip_to_earlier: single(&view.clip_to_clip_of(&earlier)),
                            earlier_to_clip: single(&earlier.clip_to_clip_of(&view)),
                            reset,
                            count: each,
                            hudless: hudless.as_ref(),
                        };
                        // One evaluation for each generated frame: 2x one,
                        // 4x three (`DLSSG.MultiFrameIndex` 1 to 3).
                        for index in 1..=each {
                            let result = evaluate(list, &evaluation, index);
                            if !succeeded(result) {
                                failure = Some(format!("evaluation {index} of {each} returned {result:#x}"));
                                break;
                            }
                        }
                    }
                    Of::Fsr(context) => {
                        // DittoSR's generation ignores the picture without the
                        // interface its configuration names, and moves all it is
                        // given: it is given that picture, and the interface is
                        // put back over its frame, unmoved ([`crate::mvfg::interface`]).
                        let bare = hudless.as_ref().filter(|h| {
                            context.library() == crate::ffx::Library::Ditto && crate::mvfg::interface_ready() && {
                                let (a, b) = (h.GetDesc(), pictures.kept.GetDesc());
                                (a.Width, a.Height, a.Format) == (b.Width, b.Height, b.Format)
                            }
                        });
                        let [right, up, forward, position] = view.axes();
                        let frame = crate::fsrfg::Frame {
                            swap_chain,
                            depth: &inputs.copies.depth,
                            vectors: &inputs.copies.vectors,
                            picture: bare.unwrap_or(&pictures.kept),
                            output: &pictures.generated[0],
                            size,
                            format,
                            render: inputs.render,
                            jitter: inputs.jitter,
                            vectors_scale: inputs.vectors_scale,
                            planes: inputs.planes,
                            fov: inputs.fov,
                            frame_ms,
                            reset,
                            position,
                            up,
                            right,
                            forward,
                            hudless: hudless.as_ref(),
                        };
                        failure = context.generate(list, &frame).err();
                        if let (None, Some(bare)) = (&failure, bare) {
                            let generated = &pictures.generated[..1];
                            if let Err(why) = crate::mvfg::interface(list, &pictures.kept, bare, generated, size, format) {
                                static SAID: AtomicBool = AtomicBool::new(false);
                                if !SAID.swap(true, Relaxed) {
                                    tracing::warn!("DittoSR frame generation: the interface not put back ({why})");
                                }
                            }
                        }
                    }
                    Of::Mvfg(context) => {
                        let frame = crate::mvfg::Frame {
                            depth: &inputs.copies.depth,
                            vectors: &inputs.copies.vectors,
                            picture: &pictures.kept,
                            outputs: &pictures.generated,
                            size,
                            format,
                            render: inputs.vectors_size,
                            vectors_scale: inputs.vectors_scale,
                            planes: inputs.planes,
                            depth_inverted: inputs.depth_inverted,
                            reset,
                        };
                        failure = context.generate(list, &frame).err();
                    }
                }
                let to_show: Vec<_> = pictures
                    .generated
                    .iter()
                    .map(|g| transition(g, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, PICTURE_REST))
                    .collect();
                list.ResourceBarrier(&to_show);
                if let Some(hudless) = &hudless {
                    list.ResourceBarrier(&[transition(
                        hudless,
                        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                        D3D12_RESOURCE_STATE_COPY_DEST,
                    )]);
                }
            }
            list.ResourceBarrier(&[transition(&pictures.kept, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, PICTURE_REST)]);
        }
    });
    // What the list names, until it has run.
    p.retire(Box::new((pictures.clone(), inputs.copies.clone(), feature.clone(), hudless.clone())));
    match made {
        Some(Some(new)) => {
            if let Some(old) = p.feature.replace(new) {
                p.retire(Box::new(old));
            }
        }
        Some(None) => p.refused = Some(wanted),
        None => {}
    }
    if !ran {
        // Nothing of ours ran: the caller's copy shows the frame.
        give_up(generator, format_args!("a list of ours did not run"));
        return aside(p, failed);
    }
    if feature.is_none() || failure.is_some() {
        failed.fetch_add(1, Relaxed);
        if let Some(why) = failure {
            static SAID: [AtomicBool; GENERATORS] = [const { AtomicBool::new(false) }; GENERATORS];
            if !SAID[generator.index()].swap(true, Relaxed) {
                tracing::error!(
                    "{} frame generation: {why}; the frame is presented as it is (said once; counted)",
                    generator.name()
                );
            }
            p.failures += 1;
            // With `LARP_FG_RESUME` the context is made again instead
            // ([`layer_saw`]), and given up after that fails too.
            if p.failures >= FAILURES_TO_GIVE_UP && !crate::fgresume::on() {
                give_up(generator, format_args!("{FAILURES_TO_GIVE_UP} generations failed in a row, the last: {why}"));
            }
        }
        // The title's picture is in ours: shown from there, once.
        p.anew = true;
        p.earlier = None;
        p.catch_up(host);
        p.show_picture(host, &pictures, Shown::Kept, p.sent, slot);
        layer_saw(p, generator, true, Some(false));
        return true;
    }
    p.failures = 0;
    p.anew = false;
    p.earlier = Some(view);
    layer_saw(p, generator, true, Some(true));
    RESETS.fetch_add(u64::from(reset), Relaxed);
    GENERATED[generator.index()].fetch_add(u64::from(each), Relaxed);
    if paced {
        p.sets[slot] = p.pictures.take();
        p.schedule.push(p.sent, each, p.interval);
        drop(presenting);
        WAITING.notify_one();
        say_running(generator, each);
        return true;
    }
    // The first generated frame now; the others and the title's own at
    // even steps of its frame time.
    p.show(host, Shown::Generated(0));
    // The steps start when the card has made that picture (`pacer`).
    p.anchor = pace_from_made().then_some((p.sent, now));
    let step = p.interval / (each + 1);
    for k in 1..each {
        p.waiting.push_back((now + step * k, Shown::Generated(k as usize)));
    }
    p.waiting.push_back((now + step * each, Shown::Kept));
    drop(presenting);
    WAITING.notify_one();
    say_running(generator, each);
    true
}

/// The layer's own generators' way back after a pause
/// ([`crate::fgresume::Rearm`]): DLSS-G through NGX, FSR, MVFG, DittoSR.
static LAYER_REARM: Mutex<crate::fgresume::Rearm> = Mutex::new(crate::fgresume::Rearm::new());

/// A present of the layer's generator `generator` ([`crate::fgresume::Rearm::see`]'s
/// `world` and `generated`): with `LARP_FG_RESUME`, says its return after a
/// pause, and where world frames come back without generated frames, its
/// context is made again at the next frame (a context refused or failing at
/// one size or memory state is not kept refused), the card's empty heaps
/// given back first where the card was near its budget; given up for the run
/// after [`crate::fgresume::REARM_GIVE_UP`] of those in a row fail.
fn layer_saw(p: &mut Presenting, generator: Generator, world: bool, generated: Option<bool>) {
    if !crate::fgresume::on() {
        return;
    }
    let step = held(&LAYER_REARM).see(Instant::now(), world, generated, crate::cardmem::pressed());
    match step {
        crate::fgresume::Step::Nothing => {}
        crate::fgresume::Step::Resumed { after, presents, rearms } => {
            crate::fgresume::say_resumed(generator.name(), after, presents, rearms);
        }
        crate::fgresume::Step::Rearm { tries, .. } if tries > crate::fgresume::REARM_GIVE_UP => {
            give_up(generator, format_args!("its context was made again {} times without a generated frame", tries - 1));
        }
        crate::fgresume::Step::Rearm { tries, memory } => {
            let given_back = if memory { crate::heaps::trim_for_watch() } else { 0 };
            tracing::info!(
                tries,
                memory,
                given_back,
                "{} frame generation: no generated frames in the world; its context is made again",
                generator.name()
            );
            p.refused = None;
            p.failures = 0;
            p.anew = true;
            p.earlier = None;
            if let Some(old) = p.feature.take() {
                p.retire(Box::new(old));
            }
        }
    }
}

/// The count asked for is more than the generator gives on this card and
/// driver (4x asked of an RTX 40, of FSR): said once each time that
/// changes, with what is generated instead.
fn say_capped((generator, each): (Generator, u32)) {
    static SAID: AtomicU32 = AtomicU32::new(0);
    // Skodar's most is 1 until Streamline says it: nothing said before.
    if generator == Generator::Skodar && !crate::skodar::most_known() {
        return;
    }
    let asked = asked();
    let key = capped_key(generator, asked, each);
    if SAID.swap(key, Relaxed) != key && key != 0 {
        tracing::warn!(
            "{} frame generation: {}x asked; this card and driver generate at most {each} to each frame, so {}x",
            generator.name(),
            asked + 1,
            each + 1
        );
    }
}

/// What [`say_capped`] tells apart: 0 where `each` is what was asked (or
/// nothing is generated), else the generator, the count asked and the
/// count given.
fn capped_key(generator: Generator, asked: u32, each: u32) -> u32 {
    if each == 0 || asked <= each { 0 } else { 1 + generator.index() as u32 * 64 + asked * 8 + each }
}

/// Every ten seconds while the layer shows generated frames: how many of
/// ours were presented for each of the title's frames since the last line
/// (`presented_each`, as Streamline's line has it: 4.00 at 4x where every
/// frame is generated to and none is dropped).
fn say_running(generator: Generator, each: u32) {
    static SINCE: Mutex<Option<(Instant, u64, u64)>> = Mutex::new(None);
    let (presents, frames) = (PRESENTS_RUN.load(Relaxed), FRAMES_RUN.load(Relaxed));
    let mut since = held(&SINCE);
    match *since {
        Some((at, p0, f0)) if at.elapsed() >= Duration::from_secs(10) => {
            tracing::info!(
                generated_each = each,
                presented_each = format_args!("{:.2}", (presents - p0) as f64 / (frames - f0).max(1) as f64),
                dropped = DROPPED_RUN.load(Relaxed),
                "{} frame generation: running (larp shows and paces)",
                generator.name()
            );
            *since = Some((Instant::now(), presents, frames));
        }
        Some(_) => {}
        None => *since = Some((Instant::now(), presents, frames)),
    }
}

/// DLSS, through Streamline: the frames generated to each of the title's
/// as last given to it (0: off); the camera of the last frame given to
/// DLSS-G; our lists (and the HUD-less picture) for the tags, which are not
/// shown by us and start no pacer.
static SL_EACH: AtomicU32 = AtomicU32::new(0);
static SL_EARLIER: Mutex<Option<View>> = Mutex::new(None);
static SL_SIDE: Mutex<Option<Presenting>> = Mutex::new(None);

/// Whether the last present was made with DLSS-G on: Streamline's state is
/// of the present before, so the first after one without is not read.
static SL_GIVEN_LAST: AtomicBool = AtomicBool::new(false);
/// Streamline's presents seen for generated frames, said when they stop and
/// start ([`crate::fgresume`]).
static SL_WATCH: Mutex<crate::fgresume::Watch> = Mutex::new(crate::fgresume::Watch::new());
/// Presents in a row DLSS-G on showed one frame, and the times it was
/// switched off for it, since it last showed more (or, with
/// `LARP_FG_RESUME`, since the last map or pause).
static SL_STUCK: AtomicU32 = AtomicU32::new(0);
static SL_TRIES: AtomicU32 = AtomicU32::new(0);

/// A present through Streamline: `None` with generated frames, else why
/// not; `world` where the title drew its world for it. Says what changed.
fn sl_watch(why: Option<crate::fgresume::Why>, world: bool) {
    use crate::fgresume::{Said, Why};
    let mut watch = held(&SL_WATCH);
    let renew = || {
        if crate::fgresume::on() {
            SL_STUCK.store(0, Relaxed);
            SL_TRIES.store(0, Relaxed);
        }
    };
    match watch.see(Instant::now(), why, world) {
        Said::Nothing => {}
        Said::Paused(why) => {
            if why == Why::NoWorld {
                renew();
            }
            tracing::info!("DLSS frame generation: paused ({}); the title's frames are presented as they are", why.says());
        }
        Said::Resumed { after, presents } => {
            renew();
            tracing::info!(
                "DLSS frame generation: resumed after {:.1} s ({presents} presents without generated frames)",
                after.as_secs_f64()
            );
        }
        Said::StillOff { why, world } => {
            let [no_world, no_camera, read_back, failed, refused, no_state, one_frame] = watch.counts();
            tracing::warn!(
                no_world,
                no_camera,
                read_back,
                failed,
                refused,
                no_state,
                one_frame,
                "DLSS frame generation: still off after {:.0} s of world frames ({}); presents without generated \
                 frames by reason since it last generated",
                world.as_secs_f64(),
                why.says()
            );
        }
    }
}

/// Streamline's frame generation off, its resources kept.
fn streamline_off() {
    crate::streamline::dlssg(false, 1);
    SL_GIVEN_LAST.store(false, Relaxed);
    SL_EACH.store(0, Relaxed);
    GENERATED_EACH.store(0, Relaxed);
    RUNNING.store(0, Relaxed);
    forget_inputs();
    *held(&SL_EARLIER) = None;
    tracing::info!("DLSS frame generation: off; the title's frames are presented as they are");
}

/// The HUD-less picture for Streamline where the title's picture is
/// stretched to the window: a render target of the window's size and
/// format, in [`PICTURE_REST`] between uses, made again when either changes.
fn sl_stretched(side: &mut Presenting, window: [u32; 2], format: DXGI_FORMAT) -> Option<ID3D12Resource> {
    static MADE: Mutex<Option<(ID3D12Resource, [u32; 2], i32)>> = Mutex::new(None);
    let mut made = held(&MADE);
    if let Some((t, w, f)) = made.as_ref()
        && *w == window
        && *f == format.0
    {
        return Some(t.clone());
    }
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(window[0]),
        Height: window[1],
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
        ..Default::default()
    };
    let t = texture(&desc, PICTURE_REST)?;
    // The one made before may still be read by lists in flight.
    if let Some((old, _, _)) = made.replace((t.clone(), window, format.0)) {
        side.retire(Box::new(old));
    }
    Some(t)
}

/// The title presents a frame with DLSS chosen, `count` frames to be
/// generated to each (0: off): its camera and inputs are given to Streamline
/// for the present the caller then makes as it always does (false: the
/// caller presents), which Streamline turns into the generated frames and
/// this one, each shown at its time. A frame without inputs (a menu, the
/// loading screen, one read back at once) has DLSS-G off for its present.
#[allow(clippy::too_many_arguments)]
fn streamline_frame(
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    shown: &crate::resource::HostTexture,
    _over: &[Over],
    size: [u32; 2],
    window: [u32; 2],
    format: DXGI_FORMAT,
    plain: bool,
    count: u32,
) -> bool {
    let _zone = larp_tracy::zone!("frame generation: Streamline's inputs");
    if count != SL_EACH.load(Relaxed) {
        if count == 0 {
            streamline_off();
            return false;
        }
        SL_EACH.store(count, Relaxed);
        GENERATED_EACH.store(count, Relaxed);
        RUNNING.store(Generator::Dlss.index() as u32 + 1, Relaxed);
        tracing::info!(
            generated_each = count,
            "DLSS frame generation: on, {count} generated to each frame of the title ({}x); Streamline presents \
             and paces",
            count + 1
        );
        warn_past_card(Generator::Dlss, count);
    }
    if count == 0 {
        return false;
    }
    TITLE_FRAMES.fetch_add(1, Relaxed);
    let inputs = held(&SUBMITTED).take();
    // The title drew its world for this present: it dispatched its upscaler.
    let world = inputs.is_some();
    let frame = crate::reflex::presenting_frame();
    let mut earlier = held(&SL_EARLIER);
    use crate::fgresume::Why;
    let off = |earlier: &mut Option<View>, counter: &AtomicU64, why: Why| {
        counter.fetch_add(1, Relaxed);
        *earlier = None;
        crate::streamline::dlssg(false, count);
        SL_GIVEN_LAST.store(false, Relaxed);
        sl_watch(Some(why), world);
        false
    };
    if plain {
        return off(&mut earlier, &STEPPED_ASIDE, Why::ReadBack);
    }
    let Some(inputs) = inputs else { return off(&mut earlier, &NO_INPUTS, Why::NoWorld) };
    let Some(view) = inputs.camera.as_ref().and_then(|camera| View::of(camera, inputs.planes, inputs.fov, inputs.depth_inverted)) else {
        return off(&mut earlier, &NO_CAMERA, Why::NoCamera);
    };
    if frame == 0 {
        // No Reflex marker carries this present: its constants would
        // match none.
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!("DLSS frame generation: a present without a Reflex frame; such frames are not generated to (said once)");
        }
        return off(&mut earlier, &FAILED[Generator::Dlss.index()], Why::Failed);
    }
    let reset = inputs.reset || earlier.is_none();
    let before = earlier.unwrap_or(view);
    let [right, up, forward, position] = view.axes();
    let scale = |v: f32| if v == 0.0 { 1.0 } else { v };
    let mut constants = crate::streamline::Constants::default();
    constants.view_to_clip = single(&view.to_clip);
    constants.clip_to_view = single(&view.from_clip);
    constants.clip_to_prev_clip = single(&view.clip_to_clip_of(&before));
    constants.prev_clip_to_clip = single(&before.clip_to_clip_of(&view));
    constants.jitter = inputs.jitter;
    // Streamline wants the vectors normalised (a screen's width is 1): the
    // upscaler's scale (to pixels of the vectors' texture) over that size,
    // as Darner gives it.
    constants.mvec_scale = [
        scale(inputs.vectors_scale[0]) / inputs.vectors_size[0].max(1) as f32,
        scale(inputs.vectors_scale[1]) / inputs.vectors_size[1].max(1) as f32,
    ];
    constants.position = position;
    constants.up = up;
    constants.right = right;
    constants.forward = forward;
    constants.near = view.near;
    constants.far = view.far;
    constants.fov = view.fov;
    constants.aspect = view.aspect;
    constants.depth_inverted = u8::from(inputs.depth_inverted);
    constants.camera_motion_included = slfg_flag(SLFG_CAMERA, 1);
    constants.motion_vectors_3d = 0;
    constants.reset = u8::from(reset);
    constants.motion_vectors_dilated = slfg_flag(SLFG_DILATED, 0);
    constants.motion_vectors_jittered = slfg_flag(SLFG_JITTERED, u8::from(inputs.vectors_jittered));
    if !crate::streamline::set_constants(frame, &constants) {
        return off(&mut earlier, &FAILED[Generator::Dlss.index()], Why::Failed);
    }
    let mut side = held(&SL_SIDE);
    if side.is_none() {
        *side = Presenting::new(host, swap_chain, (window, format));
    }
    let Some(p) = side.as_mut() else { return off(&mut earlier, &FAILED[Generator::Dlss.index()], Why::Failed) };
    // The HUD-less colour, at the back buffer's size: the title's picture
    // before its interface planes and our panel go over it (a copy where it
    // has the window's size, drawn stretched where not). With it DLSS-G
    // leaves the interface and the panel out of what it moves.
    let hudless: Option<ID3D12Resource> = if size == window {
        p.pictures_for(size, format, 0, &[]).map(|pictures| pictures.kept.clone())
    } else {
        sl_stretched(p, window, format)
    };
    let stretch = size != window;
    let mut tagged = false;
    let ran = p.run(host, |list| {
        // SAFETY: an open list of ours; the title's picture read where its
        // layout holds a copy's read or bracketed to where one does; our
        // picture and input copies in their states of rest, left in them.
        unsafe {
            if let Some(kept) = &hudless {
                if stretch {
                    let (read, unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_SHADER_RESOURCE);
                    crate::barriers::record_textures(list, &read);
                    list.ResourceBarrier(&[transition(kept, PICTURE_REST, D3D12_RESOURCE_STATE_RENDER_TARGET)]);
                    crate::planes::record(host, list, kept, window, format, &shown.texture, format, false);
                    list.ResourceBarrier(&[transition(kept, D3D12_RESOURCE_STATE_RENDER_TARGET, PICTURE_REST)]);
                    crate::barriers::record_textures(list, &unread);
                } else {
                    let (read, unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_COPY_SOURCE);
                    crate::barriers::record_textures(list, &read);
                    list.ResourceBarrier(&[transition(kept, PICTURE_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
                    list.CopyResource(kept, &shown.texture);
                    list.ResourceBarrier(&[transition(kept, D3D12_RESOURCE_STATE_COPY_DEST, PICTURE_REST)]);
                    crate::barriers::record_textures(list, &unread);
                }
            }
        }
        let extent = |w: u32, h: u32| crate::streamline::Extent { top: 0, left: 0, width: w, height: h };
        tagged = crate::streamline::tag(
            frame,
            list,
            crate::streamline::Tag {
                texture: &inputs.copies.depth,
                state: INPUT_REST.0 as u32,
                extent: extent(inputs.render[0], inputs.render[1]),
            },
            crate::streamline::Tag {
                texture: &inputs.copies.vectors,
                state: INPUT_REST.0 as u32,
                extent: extent(inputs.vectors_size[0], inputs.vectors_size[1]),
            },
            hudless.as_ref().map(|kept| crate::streamline::Tag {
                texture: kept,
                state: PICTURE_REST.0 as u32,
                extent: extent(window[0], window[1]),
            }),
        );
    });
    p.retire(Box::new((hudless.clone(), inputs.copies.clone())));
    if !ran || !tagged {
        return off(&mut earlier, &FAILED[Generator::Dlss.index()], Why::Failed);
    }
    crate::streamline::dlssg(true, count);
    *earlier = Some(view);
    // The state read below is of the present before this one: of none of
    // DLSS-G's where that was made without it.
    let lagging = !SL_GIVEN_LAST.swap(true, Relaxed);
    RESETS.fetch_add(u64::from(reset), Relaxed);
    GENERATED[Generator::Dlss.index()].fetch_add(u64::from(count), Relaxed);
    // How DLSS-G stands (as of the last present), each frame: a change of
    // status is said at once, the rest every ten seconds or so. As Darner
    // does: on, asked for 2 or more, yet showing one frame a present for
    // SL_STUCK_AFTER presents in a row, it is switched off (on again at the
    // next frame), at most SL_STUCK_TRIES times until it shows more again
    // (with `LARP_FG_RESUME`: then every ten times that, and counted anew
    // after each map or pause).
    let state = crate::streamline::dlssg_state();
    let (set_result, state_result) = crate::streamline::dlssg_results();
    let Some((status, presented, most)) = state else {
        if !lagging {
            sl_watch(Some(Why::NoState(state_result)), true);
        }
        return false;
    };
    // The panel's shown rate (F9) counts the frames Streamline added to the last present.
    crate::overlay::perf::presented_more(u64::from(presented.saturating_sub(1)));
    // What the menu offers and a count asked for is held to.
    DLSS_MOST.store(most, Relaxed);
    static STATUS: AtomicU32 = AtomicU32::new(0);
    if STATUS.swap(status, Relaxed) != status {
        tracing::warn!(
            status = format_args!("{status:#x}"),
            "DLSS frame generation: DLSS-G status changed (0 fine; bits: 1 resolution too low, \
             2 Reflex not seen, 4 HDR format, 8 constants invalid, 16 GetCurrentBackBufferIndex not called)"
        );
    }
    if lagging {
        return false;
    }
    sl_watch(
        match (presented >= 2, set_result) {
            (true, _) => None,
            (false, 0) => Some(Why::OneFrame),
            (false, r) => Some(Why::Refused(r)),
        },
        true,
    );
    const SL_STUCK_AFTER: u32 = 90;
    const SL_STUCK_TRIES: u32 = 3;
    let tries = SL_TRIES.load(Relaxed);
    if presented >= 2 {
        SL_STUCK.store(0, Relaxed);
        SL_TRIES.store(0, Relaxed);
    } else if tries < SL_STUCK_TRIES || crate::fgresume::on() {
        let stuck = SL_STUCK.fetch_add(1, Relaxed) + 1;
        if stuck >= if tries < SL_STUCK_TRIES { SL_STUCK_AFTER } else { SL_STUCK_AFTER * 10 } {
            SL_STUCK.store(0, Relaxed);
            let tries = SL_TRIES.fetch_add(1, Relaxed) + 1;
            // With `LARP_FG_RESUME`: DLSS-G checks the card's budget when it
            // is switched on, so where Streamline warned of memory the card's
            // empty heaps are given back first; and the camera starts anew
            // (as vodka's re-arm).
            let resume = crate::fgresume::on();
            let memory = resume && (set_result == crate::fgresume::OUT_OF_VRAM || state_result == crate::fgresume::OUT_OF_VRAM);
            let given_back = if memory { crate::heaps::trim_for_watch() } else { 0 };
            if resume {
                *earlier = None;
            }
            crate::streamline::dlssg(false, count);
            SL_GIVEN_LAST.store(false, Relaxed);
            tracing::warn!(
                presents = stuck,
                tries,
                given_back,
                status = format_args!("{status:#x}"),
                "DLSS frame generation: showed one frame a present that long; switched off to be \
                 switched on again"
            );
        }
    }
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = held(&LAST);
    if last.is_none_or(|t| t.elapsed() >= Duration::from_secs(10)) {
        *last = Some(Instant::now());
        tracing::info!(
            status = format_args!("{status:#x}"),
            presented_each = presented,
            most_generated = most,
            hudless = hudless.is_some(),
            "DLSS frame generation: running"
        );
    }
    false
}

/// Skodar: the camera of the last frame given to Streamline (for how the
/// camera moved to the next); our lists for the colour without the
/// interface; and the textures it is drawn into, taken in turn (as the input
/// copies: Streamline reads them after the present) with the size and format
/// they were made for.
static SKODAR_EARLIER: Mutex<Option<View>> = Mutex::new(None);
static SKODAR_SIDE: Mutex<Option<Presenting>> = Mutex::new(None);
static SKODAR_HUDLESS: Mutex<Option<(Vec<ID3D12Resource>, usize, [u32; 2], i32)>> = Mutex::new(None);

/// The next of Skodar's textures for the colour without the interface, of
/// `window`'s size and `format`, render targets in [`PICTURE_REST`] between
/// uses. Made again when either changes; the ones before stay held where
/// they were given ([`SKODAR_KEPT`]).
fn skodar_hudless_texture(window: [u32; 2], format: DXGI_FORMAT) -> Option<ID3D12Resource> {
    let mut slot = held(&SKODAR_HUDLESS);
    if slot.as_ref().is_none_or(|(_, _, w, f)| *w != window || *f != format.0) {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(window[0]),
            Height: window[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
            ..Default::default()
        };
        let made = (0..COPY_SETS).map(|_| texture(&desc, PICTURE_REST)).collect::<Option<Vec<_>>>()?;
        *slot = Some((made, 0, window, format.0));
    }
    let (textures, next, _, _) = slot.as_mut()?;
    let at = *next % textures.len();
    *next = at + 1;
    Some(textures[at].clone())
}

/// The colour without the interface for Skodar, drawn at the back buffer's
/// size into the next of its textures on a list of ours that runs before the
/// present: the title's picture where its interface lies over it in planes
/// of the present (`over`), else the copy the layer took before the title's
/// interface composite (`crate::hudless`); none where there is neither.
#[allow(clippy::too_many_arguments)]
fn skodar_hudless(
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    shown: &crate::resource::HostTexture,
    over: &[Over],
    copy: Option<&ID3D12Resource>,
    window: [u32; 2],
    format: DXGI_FORMAT,
) -> Option<ID3D12Resource> {
    if over.is_empty() && copy.is_none() {
        return None;
    }
    let target = skodar_hudless_texture(window, format)?;
    let mut side = held(&SKODAR_SIDE);
    if side.is_none() {
        *side = Presenting::new(host, swap_chain, (window, format));
    }
    let p = side.as_mut()?;
    let mut drawn = false;
    let ran = p.run(host, |list| {
        // SAFETY: an open list of ours; the title's picture read where its
        // layout holds a shader's read or bracketed to where one does; the
        // layer's copy read from its state of rest and put back; our texture
        // from its state of rest, left in it.
        unsafe {
            list.ResourceBarrier(&[transition(&target, PICTURE_REST, D3D12_RESOURCE_STATE_RENDER_TARGET)]);
            if !over.is_empty() {
                let (read, unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_SHADER_RESOURCE);
                crate::barriers::record_textures(list, &read);
                drawn = crate::planes::record(host, list, &target, window, format, &shown.texture, format, false);
                crate::barriers::record_textures(list, &unread);
            } else if let Some(copy) = copy {
                let viewed = copy.GetDesc().Format;
                list.ResourceBarrier(&[transition(copy, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)]);
                drawn = crate::planes::record(host, list, &target, window, format, copy, viewed, false);
                list.ResourceBarrier(&[transition(copy, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COPY_DEST)]);
            }
            list.ResourceBarrier(&[transition(&target, D3D12_RESOURCE_STATE_RENDER_TARGET, PICTURE_REST)]);
        }
    });
    p.retire(Box::new((target.clone(), copy.cloned())));
    (ran && drawn).then_some(target)
}

/// The title's camera for Skodar ([`crate::skodar::Camera`]) from its view
/// this frame and the frame before's (the same where there was none).
fn skodar_camera(view: &View, before: &View) -> crate::skodar::Camera {
    let [right, up, forward, position] = view.axes();
    crate::skodar::Camera {
        view_to_clip: single(&view.to_clip),
        clip_to_view: single(&view.from_clip),
        clip_to_prev_clip: single(&view.clip_to_clip_of(before)),
        prev_clip_to_clip: single(&before.clip_to_clip_of(view)),
        position,
        up,
        right,
        forward,
        near: view.near,
        far: view.far,
        fov: view.fov,
        aspect: view.aspect,
    }
}

/// [`present`] with Skodar: the frame's depth and motion vectors are tagged
/// (with the title's camera and the colour without the interface, where
/// there are) and Streamline's swap chain makes and paces the generated
/// frames at the host's own present; ours shows nothing. Always false: the
/// caller presents, through Streamline's proxy. (The larp-framegen build's.)
#[allow(clippy::too_many_arguments)]
fn present_skodar(
    host: &Host,
    swap_chain: &IDXGISwapChain3,
    (shown, over, hudless_copy): (&crate::resource::HostTexture, &[Over], Option<ID3D12Resource>),
    window: [u32; 2],
    format: DXGI_FORMAT,
    plain: bool,
    (generator, wanted): (Generator, u32),
) -> bool {
    {
        // Our own generator's pictures, if it ran, are let go first.
        let mut presenting = held(&PRESENTING);
        if presenting.is_some() {
            switch(&mut presenting, host, swap_chain, (window, format), (generator, 0));
        }
    }
    let _zone = larp_tracy::zone!("frame generation: Skodar present");
    TITLE_FRAMES.fetch_add(1, Relaxed);
    let inputs = held(&SUBMITTED).take();
    let count = if plain { 0 } else { wanted };
    if count > 0 && inputs.is_none() {
        NO_INPUTS.fetch_add(1, Relaxed);
    }
    if plain && wanted > 0 {
        STEPPED_ASIDE.fetch_add(1, Relaxed);
    }
    if inputs.as_ref().is_some_and(|i| i.reset) {
        RESETS.fetch_add(1, Relaxed);
    }
    let mut earlier = held(&SKODAR_EARLIER);
    // The title's camera, as its viewport record gives it for the dispatch.
    let view = inputs
        .as_ref()
        .and_then(|i| i.camera.as_ref().and_then(|camera| View::of(camera, i.planes, i.fov, i.depth_inverted)));
    let camera = view.as_ref().map(|view| skodar_camera(view, earlier.as_ref().unwrap_or(view)));
    // The colour without the interface, only where frames are generated.
    let hudless = if count > 0 && inputs.is_some() {
        skodar_hudless(host, swap_chain, shown, over, hudless_copy.as_ref(), window, format)
    } else {
        None
    };
    let frame = inputs.as_ref().map(|i| crate::skodar::Frame {
        depth: &i.copies.depth,
        vectors: &i.copies.vectors,
        render: i.render,
        vectors_size: i.vectors_size,
        vectors_scale: i.vectors_scale,
        jitter: i.jitter,
        // With the title's camera, also where there is no frame before to
        // move from.
        reset: i.reset || (camera.is_some() && earlier.is_none()),
        planes: i.planes,
        fov: i.fov,
        depth_inverted: i.depth_inverted,
        vectors_jittered: i.vectors_jittered,
        camera,
        hudless: hudless.as_ref().map(|t| (t, PICTURE_REST.0 as u32)),
    });
    let on = crate::skodar::present(crate::reflex::presenting_frame(), frame.as_ref(), window, swap_chain_buffers(), count);
    // The camera generated from, for the next frame; none after a frame not
    // generated to (the next starts anew).
    *earlier = if on { view } else { None };
    drop(earlier);
    // What Streamline was given outlives its work on the card
    // ([`SKODAR_KEPT`]).
    {
        let mut kept = held(&SKODAR_KEPT);
        kept.push_back(inputs.as_ref().map(|i| Box::new((i.copies.clone(), hudless.clone())) as Box<dyn std::any::Any + Send>));
        while kept.len() > SKODAR_KEEP {
            kept.pop_front();
        }
    }
    // Asked for and Streamline there: the count stands from now, so the
    // next frames' depth and motion vectors are copied ([`dispatched`]);
    // Streamline turns on at the first present that tags them.
    let each = if on {
        count.min(crate::skodar::generating().max(1))
    } else if wanted > 0 && crate::skodar::ready() {
        wanted
    } else {
        0
    };
    let index = generator.index();
    if on {
        GENERATED[index].fetch_add(u64::from(each), Relaxed);
    } else if count > 0 && inputs.is_some() {
        FAILED[index].fetch_add(1, Relaxed);
    }
    let before = GENERATED_EACH.swap(each, Relaxed);
    RUNNING.store(if each > 0 { index as u32 + 1 } else { 0 }, Relaxed);
    if before != each {
        tracing::info!(generated_each = each, streamline_on = on, "Skodar frame generation: {each} generated to each frame of the title");
        warn_past_card(Generator::Skodar, each);
    }
    if crate::fgresume::on() && wanted > 0 && !plain && crate::skodar::ready() {
        // Streamline's count shown for the present before (0: not read yet).
        let generated = match (inputs.is_some(), on, crate::skodar::shown_each()) {
            (false, _, _) => None,
            (true, false, _) => Some(false),
            (true, true, 0) => None,
            (true, true, shown) => Some(shown >= 2),
        };
        let step = held(&SKODAR_REARM).see(Instant::now(), inputs.is_some(), generated, crate::skodar::out_of_vram());
        match step {
            crate::fgresume::Step::Nothing => {}
            crate::fgresume::Step::Resumed { after, presents, rearms } => {
                crate::fgresume::say_resumed(generator.name(), after, presents, rearms);
            }
            crate::fgresume::Step::Rearm { tries, memory } => {
                let given_back = if memory { crate::heaps::trim_for_watch() } else { 0 };
                tracing::info!(
                    tries,
                    memory,
                    given_back,
                    "Skodar frame generation: no generated frames in the world; re-armed"
                );
                crate::skodar::rearm(window, swap_chain_buffers());
                *held(&SKODAR_EARLIER) = None;
            }
        }
    }
    false
}

/// Skodar's way back after a pause ([`crate::fgresume::Rearm`]).
static SKODAR_REARM: Mutex<crate::fgresume::Rearm> = Mutex::new(crate::fgresume::Rearm::new());

/// The swap chain's buffers are about to be made again: nothing of ours
/// waits to be shown, and no list of ours that names a buffer still runs.
pub(crate) fn before_resize() -> bool {
    crate::skodar::resizing();
    // Skodar starts anew after the resize; its lists for the colour without
    // the interface have run.
    *held(&SKODAR_EARLIER) = None;
    if let Some(p) = held(&SKODAR_SIDE).as_ref() && !p.wait() {
        return false;
    }
    if crate::streamline::active() && SL_EACH.load(Relaxed) != 0 {
        // Off for the resize (DLSS-G presents on a thread of its own while
        // on); the next frame with inputs turns it on again.
        crate::streamline::dlssg(false, SL_EACH.load(Relaxed));
        SL_GIVEN_LAST.store(false, Relaxed);
        *held(&SL_EARLIER) = None;
        if let Some(p) = held(&SL_SIDE).as_ref() && !p.wait() {
            return false;
        }
    }
    let mut presenting = held(&PRESENTING);
    let Some(p) = presenting.as_mut() else { return true };
    while let Some(pic) = p.schedule.finish_oldest() { dropped(pic.skipped); }
    p.schedule = cadence::Schedule::default();
    dropped(p.waiting.len() as u64);
    p.waiting.clear();
    p.anchor = None;
    p.anew = true;
    p.earlier = None;
    if !p.wait() { return false; }
    p.sets = Default::default();
    true
}

/// Whether the steps between shown pictures start when the card has made
/// the first generated one (`LARP_FG_PACE_MADE`, on unless `0`) or at the
/// title's present, as before.
fn pace_from_made() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_FG_PACE_MADE").map_or(true, |v| v.trim() != "0"))
}

/// The thread that shows the pictures that wait, each at its time.
fn pacer() {
    crate::host::frame_thread();
    crate::perf_flags::raise_if_relay_priority();
    let Some(host) = crate::host::host() else { return };
    let mut presenting = held(&PRESENTING);
    loop {
        if let Some(p) = presenting.as_mut() && !p.schedule.is_empty() {
            // SAFETY: a generation list signals this fence before a batch is queued.
            let completed = unsafe { p.fence.GetCompletedValue() };
            match p.schedule.tick(completed, Instant::now()) {
                cadence::Tick::Show(pic) => p.send_scheduled(host, pic, false),
                cadence::Tick::Fence => {
                    drop(presenting);
                    std::thread::sleep(Duration::from_micros(350));
                    presenting = held(&PRESENTING);
                }
                cadence::Tick::At(at) => {
                    // Recheck the queue after releasing the lock. A resize or
                    // menu change may have replaced the frame we waited for.
                    drop(presenting);
                    let target = at.min(Instant::now() + Duration::from_millis(6));
                    crate::perf_flags::wait_until(target);
                    let woke = Instant::now();
                    presenting = held(&PRESENTING);
                    if let Some(p) = presenting.as_mut() {
                        p.schedule.on_wake(target, woke, Instant::now());
                    }
                }
                cadence::Tick::Idle => {}
            }
            continue;
        }
        // Wait briefly for the first picture. Through 4x keep the original shift.
        // At 5x and 6x fit the remaining pictures before the title deadline.
        if let Some(p) = presenting.as_mut()
            && let Some((value, since)) = p.anchor
        {
            // SAFETY: our fence.
            let made = unsafe { p.fence.GetCompletedValue() } >= value;
            let took = since.elapsed();
            let most = ready_wait_budget(p.interval, p.waiting.len() as u32);
            if made || took >= most {
                p.anchor = None;
                apply_ready_delay(&mut p.waiting, since, took.min(most));
            } else {
                presenting = WAITING
                    .wait_timeout(presenting, Duration::from_micros(500))
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
                continue;
            }
        }
        let due = presenting.as_ref().and_then(|p| p.waiting.front().map(|(at, _)| *at));
        presenting = match due {
            None => WAITING.wait(presenting).unwrap_or_else(|e| e.into_inner()),
            Some(at) => {
                let now = Instant::now();
                const SPIN_LEAD: Duration = Duration::from_micros(1500);
                if at > now && crate::perf_flags::precise_wait() && at - now <= SPIN_LEAD {
                    // The last of the wait with the lock let go, so a present is never held (SomeRandomGame).
                    drop(presenting);
                    crate::perf_flags::precise_sleep(at - now);
                    held(&PRESENTING)
                } else if at > now {
                    let lead = if crate::perf_flags::precise_wait() { SPIN_LEAD } else { Duration::ZERO };
                    WAITING.wait_timeout(presenting, at - now - lead).unwrap_or_else(|e| e.into_inner()).0
                } else {
                    if let Some(p) = presenting.as_mut()
                        && let Some((shown, skipped)) = take_due(&mut p.waiting, now)
                    {
                        if skipped != 0 { dropped(skipped); }
                        let _zone = larp_tracy::zone!("frame generation: show a waiting picture");
                        p.show(host, shown);
                    }
                    presenting
                }
            }
        };
    }
}

/// The report's line (diagnostics builds): what was counted since the last;
/// none for a stretch it was off all through.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let seconds = held(&LAST).replace(Instant::now()).map_or(0.0, |last| last.elapsed().as_secs_f64());
    if generated_each() == 0 && TITLE_FRAMES.load(Relaxed) == 0 {
        return;
    }
    let take = |v: &AtomicU64| v.swap(0, Relaxed) as f64;
    let per_second = |v: f64| if seconds > 0.0 { v / seconds } else { 0.0 };
    let [dlss, fsr, mvfg, ditto, skodar] = Generator::ALL.map(|g| g.index());
    for (name, index) in [("MVFG", mvfg), ("DittoSR", ditto), ("Skodar", skodar)] {
        tracing::debug!(
            "  frame generation by {name}: per second {:.1} frames generated; per frame of the title {:.2} failed",
            per_second(take(&GENERATED[index])),
            take(&FAILED[index]) / frames,
        );
    }
    let (presented, title) = (take(&PRESENTED), take(&TITLE_FRAMES));
    tracing::debug!(
        "  frame generation {}: per second {:.1} frames generated by DLSS and {:.1} by FSR, {:.1} presented by \
         it, {:.1} of the title's frames; per frame of the title {:.2} input copies, {:.2} presented as they are \
         for no submitted dispatch, {:.2} for no camera, {:.2} read back at once, {:.2} failed with DLSS and \
         {:.2} with FSR (generation, feature or list), {:.2} resets, {:.2} of its own pictures shown late (the \
         next frame was there), {:.2} generated pictures let go; {} inputs of lists never submitted; since the \
         start {} features made (NGX's and FSR's), {} input copy pairs",
        match (running(), generated_each()) {
            (Some(generator), n) if n != 0 => format!("{} {}x", generator.name(), n + 1),
            _ => "off".to_owned(),
        },
        per_second(take(&GENERATED[dlss])),
        per_second(take(&GENERATED[fsr])),
        per_second(presented),
        per_second(title),
        take(&COPIED) / frames,
        take(&NO_INPUTS) / frames,
        take(&NO_CAMERA) / frames,
        take(&STEPPED_ASIDE) / frames,
        take(&FAILED[dlss]) / frames,
        take(&FAILED[fsr]) / frames,
        take(&RESETS) / frames,
        take(&LATE) / frames,
        take(&DROPPED) / frames,
        UNSUBMITTED.swap(0, Relaxed),
        FEATURES.load(Relaxed),
        COPIES_MADE.load(Relaxed),
    );
}

#[cfg(test)]
mod small_card_tests {
    use super::small_card;

    #[test]
    fn under_10_gb_frame_generation_shows_at_most_2x() {
        assert_eq!(small_card(5, 8018), 1);
        assert_eq!(small_card(5, 32768), 5);
        assert_eq!(small_card(3, 8018), 1); // the player's "8 GB" card: 4x/3x -> 2x
        assert_eq!(small_card(2, 6144), 1);
        assert_eq!(small_card(1, 8018), 1); // 2x stays
        assert_eq!(small_card(0, 8018), 0); // off stays
        assert_eq!(small_card(3, 0), 3); // card not known yet: nothing held
        assert_eq!(small_card(3, 16303), 3); // 16 GB
        assert_eq!(small_card(3, 10240), 3); // 10 GB
    }
}
