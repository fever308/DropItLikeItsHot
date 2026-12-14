//! The title's graphics settings the layer offers the player (the
//! settings file and the menu over the game, `larp_hle::settings`):
//! where each lies in the title's settings block, its type, the values
//! offered, and when a change reaches the picture.
//!
//! The block (0x6F8 bytes) is the one `frame_settings_mgr_apply` takes
//! and makes current: a profile part at +0x10 and the system part at
//! +0x450, whose graphics part is at +0x460, its advanced graphics part
//! at +0x4E0 and its video part at +0x628. Offsets here are of the
//! block, as read in the title's code.

/// The size of a settings block.
pub const BLOCK_SIZE: usize = 0x6F8;

/// How a field is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One byte, 0 or 1.
    Bool,
    U32,
    I32,
    F32,
}

/// What an option sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A field of the title's settings block, at this offset.
    Field { at: usize, kind: Kind },
    /// The render size while an upscaler of ours answers the title's, as
    /// a part of the output size (`apps/larp` `fsr_render_size`).
    UpscalerScale,
    /// The render size while the title's own upscaler answers (Upscaler off: its temporal
    /// anti-aliasing resolves and scales the scene up), as a part of the output size; 1 is native
    /// (`larp_gpu::dlss` `ask_own_scale`, `apps/larp` `temporal_scale`).
    OwnScale,
    /// The driver's low latency mode (`larp_gpu::reflex`): 0 off, 1 on,
    /// 2 on with boost.
    Reflex,
    /// What answers the title's upscaler (`larp_gpu::dlss`): 0 the
    /// title's own, 1 DLSS, 2 FSR.
    Upscaler,
    /// The upscaled picture's sharpening (`larp_gpu::sharpen`): 0 off
    /// to 1.
    Sharpening,
    /// The upscalers' own auto exposure (DLSS, Ray Reconstruction, FSR;
    /// `larp_gpu::dlss` `ask_auto_exposure`): 0 off (the title's exposure), 1 on.
    UpscalerAutoExposure,
    /// Live exposure brightness offset in EV (`larp_gpu::planes`): -2.0 to +2.0.
    Exposure,
    /// The radar on a native ultrawide output (`larp_gpu::hud_layout`):
    /// 0 centered with the rest of the HUD, 1 at the screen's left edge.
    HudPlacement,
    /// The radar's size there (`larp_gpu::hud_layout`): 0.5 to 1.5.
    HudScale,
    /// The pictures frame generation makes to each of the title's frames
    /// (`larp_gpu::dlssfg`): 0 none, 1 to 3.
    FrameGeneration,
    /// What generates them (`larp_gpu::dlssfg`): 1 DLSS, 2 FSR.
    FrameGenerator,
    /// The levels below the title's choice every streamed texture is asked
    /// for (`larp_gpu::cardmem` `ask_texture_drop`): 0 to 2.
    TextureDetail,
    /// The title's first-person view (`larp_hle::firstperson`): 0 off,
    /// 1 on.
    FirstPerson,
    /// Opt-in NVAPI CPU-Visible VRAM (CVV) for NVIDIA GPUs with Resizable BAR /
    /// expanded BAR1 (> 256 MiB) when D3D12 `GPU_UPLOAD` is unavailable: 0 off, 1 on.
    NvapiCvv,
    /// A size, two u32 fields of the title's settings block: the width at
    /// `width_at`, the height at `height_at`. Its choices' values are
    /// [`size`]'s.
    OutputSize { width_at: usize, height_at: usize },
    /// The performance panel (`larp_gpu::overlay::perf`): where it goes,
    /// its size, what it shows and its background. Its choices' values
    /// are the panel's own numbers.
    Perf(Perf),
    /// The pads (`larp_hle` gameinput, `apps/larp` prompts): read once at
    /// the start, by the text of the choice.
    Pad(PadPart),
    /// Game options of the layer's own (`larp_hle`): [`Extra`].
    Extra(Extra),
    /// The monitor the window opens on (`larp_gpu::monitor`): 0 the primary
    /// one, else its number in Windows' order.
    Monitor,
    /// DLSS multi frame generation past 2x on RTX 40 cards
    /// (`larp_gpu::mfg_unlock`): 0 off, 1 on.
    MfgUnlock,
    /// The layer's cap on pictures shown a second (`larp_gpu::framecap`):
    /// 0 off, 1 auto (just under the monitor's refresh), else the number.
    FrameCap,
    /// The layer's frame pacing (`larp_gpu::framecap`): 0 the cap alone,
    /// 1 smooth.
    FramePacing,
    /// One setting of the HDR tone mapping before the interface
    /// (`larp_gpu::tonemap`, hdr-larp's): `field` its dword
    /// (`larp_gpu::tonemap::Field`), the tone mapper's with -1 for off.
    HdrTonemap { field: u8 },
    /// The video memory limit (`larp_gpu::cardmem::ask_percent`): 0 none, else
    /// 50 to 90 percent of the card's own memory.
    VramLimit,
    /// The kept textures' cap (`larp_gpu::mips::ask_kept`): MiB.
    KeptTextures,
    /// The automatic kept textures' cap
    /// (`larp_gpu::mips::ask_auto_cap`): 0 off, 1 on.
    KeptAutoCap,
    /// Read by the launcher, not the game: whether Play prepares the
    /// shaders first (`larp precompile`), by the text of the choice.
    Launcher,
    /// An option of the World page (Skodar's): [`World`].
    World(World),
    /// A knob of the DualSense page (StrangerIX's), applied live by `larp_hle`'s gameinput
    /// (`ds_knob`): [`DsKnob`].
    DualSense(DsKnob),
    /// PR #248/#282's ray-tracing tuning (`larp_hle::rt_clarity`), off unless asked: [`RtKnob`].
    RtTuning(RtKnob),
}

/// A part of PR #248's ray-tracing tuning (sov87), not yet verified: off by default and not in
/// the launcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RtKnob {
    /// The RT denoisers' clarity: 0 off (the title's), 1 crisp, 2 raw (`rr_passthrough`), 3 gi
    /// (crisp's GI part alone), 4 max, 5 auto (raw with DLSS Ray Reconstruction, else crisp).
    Clarity,
    /// Ultra's clean upgrades written into the GI High row: 0 off, 1 on.
    HighPlus,
}

/// A knob of the DualSense page (StrangerIX's, with Darner's PS5 handling), live. Each default is the
/// console's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DsKnob {
    /// No trigger effect, motor rumble or haptics on menus, the map, a pause or the weapon wheel: 0 off, 1 on.
    MenuQuiet,
    /// The PS5's "Vibration & Haptics Strength": 0 to 10.
    Strength,
    /// The share of every vibration felt (the trigger buzz gets half the cut): 10 to 100 percent.
    Comfort,
    /// The haptics' loudness on the actuators: dB.
    HapticsVolume,
    /// An upward compressor for quiet steady haptics (engine, road, water): 0 to 200 percent.
    HapticsBoost,
    /// The loud hits held down and the lowest thumps cut: 0 off, 1 on.
    HapticsSoftening,
    /// In a plane, an air rumble while the left stick is held off centre: 0 to 200 percent.
    Turbulence,
    /// The haptics as HID reports to a DualSense on Bluetooth (a test, on by default): 0 off, 1 on.
    BtHaptics,
    /// The motors' share of the title's rumble: 0 to 100 percent.
    MotorRumble,
    /// The motors' rumble raised over the title's: 100 to 300 percent, each motor at most its full speed.
    RumbleBoost,
    /// The PS5 build's "Adaptive Triggers Resistance": 0 off, 1 on.
    TriggerResistance,
    /// The PS5 build's "Adaptive Triggers Vibration": 0 off, 1 on.
    TriggerBuzz,
    /// Steps added to the title's trigger shapes in a vehicle of this class (vehicle+250: 0 car, 1 plane,
    /// 5 bicycle, 7 motorbike, 9 boat): -4 to +5.
    ClassForce(u8),
    /// On foot, in proportion to the title's force: -3 to +4.
    FootForce,
    /// The PS5's "Adaptive Speed Limiter" (the R2 notch): 0 off, 1 on.
    SpeedLimiter,
    /// A click at 30-50% of L2 in a vehicle when the title sends no brake shape: 0 off, 1 on.
    BrakeClick,
    /// The DualSense diagnosis in the log, F8 marks: 0 off, 1 on.
    DebugLog,
    /// Small time-stamped pictures in `data\ds-shots` with the diagnosis: 0 off, 1 on.
    DebugPictures,
}

/// An option of the World page (Skodar's creative in-game tools), applied by `apps/larp`
/// `weather_pick` (in the title's weather update) and `fov`, and the cursor by `larp_hle`'s
/// gameinput. Each default leaves the game's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum World {
    /// 0 the game's own, else the index of [`WEATHERS`]' choice: a base weather set and kept.
    Weather,
    /// 0 the game's own lookup, else the index of [`SEASONS`]' choice: whose version of the
    /// weather is set.
    Season,
    /// Minutes of play a chosen weather is held ([`HOLDS`]; default [`HOLD_DEFAULT`]), 0 until
    /// Clear weather (the menu's row, `larp_hle::settings::menu`).
    WeatherHold,
    /// 0 the game's clock left alone, else the hour + 1 ([`TIMES`]), set once when chosen.
    TimeOfDay,
    /// A multiple of the game's own day ([`DAY_LENGTHS`]).
    DayLength,
    /// The game camera's field of view times the value ([`FOVS`]), third and first person.
    FieldOfView,
    /// 0 off, 1 the cursor never shown over the game's window.
    HideCursor,
    /// The ambient and scenario people the game spawns, as a share of its own density
    /// ([`DENSITIES`]; `larp_hle::population`, vodka's).
    CrowdDensity,
    /// The road and parked vehicles the game spawns, as a share of its own density
    /// ([`DENSITIES`]; `larp_hle::population`, vodka's).
    TrafficDensity,
}

/// A setting of the performance panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perf {
    /// 0 top left to 5 bottom right.
    Position,
    /// In percent.
    Size,
    /// 0 full, 1 compact.
    Layout,
    /// 0 see-through, 1 solid.
    Background,
    /// The colours of every panel larp draws (the F10 menu, this panel, the shaders' progress;
    /// `larp_gpu::overlay::theme`): 0 dark, 1 light, 2 high contrast, 3 OLED black.
    Theme,
    /// Their accent: 0 orange, 1 blue, 2 green, 3 purple, 4 red, 5 pink.
    Accent,
}

/// A setting of the pads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadPart {
    /// The title's button pictures (`LARP_PROMPTS`).
    Prompts,
    /// A DualSense's adaptive triggers (`LARP_DS_TRIGGERS`).
    Triggers,
    /// A DualSense's lightbar (`LARP_DS_LIGHTBAR`).
    Lightbar,
    /// The pads' motors (`LARP_RUMBLE`).
    Rumble,
    /// How strong a DualSense's trigger effects are (`LARP_DS_TRIGGER_STRENGTH`).
    TriggerStrength,
    /// A DualSense's haptics on its actuators (`LARP_DS_HAPTICS`).
    Haptics,
    /// The cursor hidden in fullscreen while a pad plays (`LARP_PAD_HIDES_CURSOR`).
    HidesCursor,
    /// The pad's View button held half a second switches first person, as F7 does
    /// (`larp_hle` gameinput `viewhold`, `LARP_PAD_FIRST_PERSON_HOLD`): 0 off, 1 on. Live.
    FirstPersonHold,
}

/// A game option of the layer's own (QoL ports for 1.2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    /// The first-person camera's horizontal field of view at 16:9, in
    /// degrees (`larp_hle::firstperson`): 0 the game's own, 70 to 120.
    FirstPersonFov,
    /// The pause menu's Exit Game (`larp_hle::exitgame`): read once at the
    /// start, 0 off, 1 on.
    ExitGame,
    /// The locale the title is given for its text and subtitles
    /// (`larp_hle` modules' `language`): read once at the start, by the
    /// text of the choice; `auto` Windows' own.
    GameLanguage,
}

impl Target {
    /// The text of what the layer does with one of its own options left
    /// at default; `None` for a field of the title's, whose default is the
    /// title's value.
    pub const fn layer_default(self) -> Option<&'static str> {
        match self {
            Target::Field { .. } => None,
            Target::OutputSize { .. } => Some("auto: this display's size"),
            Target::Upscaler => Some("DLSS where the card has it, else FSR"),
            Target::UpscalerScale => Some("performance"),
            Target::OwnScale => Some("2/3, the game's own"),
            Target::Sharpening => Some("off"),
            Target::UpscalerAutoExposure => Some("off: the game's exposure"),
            Target::Exposure => Some("0.0 EV"),
            Target::HudPlacement => Some("centered"),
            Target::HudScale => Some("100%"),
            Target::Reflex => Some("off; on with frame generation"),
            Target::FrameGeneration => Some("off"),
            Target::FrameGenerator => Some("Skodar where the card runs it, else DLSS, else FSR"),
            Target::TextureDetail => Some("full"),
            Target::FirstPerson => Some("off"),
            Target::NvapiCvv => Some("off"),
            Target::Perf(Perf::Position) => Some("top left"),
            Target::Perf(Perf::Size) => Some("100%"),
            Target::Perf(Perf::Layout) => Some("full"),
            Target::Perf(Perf::Background) => Some("see-through"),
            Target::Perf(Perf::Theme) => Some("dark"),
            Target::Perf(Perf::Accent) => Some("orange"),
            Target::Pad(PadPart::Prompts) => Some("PlayStation with a DualSense or DS4, else Xbox"),
            Target::Pad(PadPart::Triggers) => Some("on with a DualSense at the start"),
            Target::Pad(PadPart::Lightbar) => Some("the game's colours with a PlayStation pad at the start"),
            Target::Pad(PadPart::Rumble) => Some("on"),
            Target::Pad(PadPart::TriggerStrength) => Some("100%"),
            Target::Pad(PadPart::Haptics) => Some("on"),
            Target::Extra(Extra::FirstPersonFov) => Some("the game's"),
            Target::Extra(Extra::ExitGame) => Some("on"),
            Target::Extra(Extra::GameLanguage) => Some("auto: Windows' language"),
            Target::Pad(PadPart::HidesCursor) => Some("on"),
            Target::Pad(PadPart::FirstPersonHold) => Some("off"),
            Target::Monitor => Some("primary"),
            Target::MfgUnlock => Some("off"),
            Target::FrameCap => Some("off"),
            Target::FramePacing => Some("off"),
            Target::HdrTonemap { field: 0 } => Some("off"),
            Target::HdrTonemap { field: 1 } => Some("the display's peak"),
            Target::HdrTonemap { .. } => Some("neutral (hdr-larp's Reference preset)"),
            Target::VramLimit => Some("off: the system's budget"),
            Target::KeptTextures => Some("a 24th of the target (128 MB to 1 GB)"),
            Target::KeptAutoCap => Some("on"),
            Target::Launcher => Some("auto"),
            Target::World(World::Weather | World::Season) => Some("the game's"),
            Target::World(World::WeatherHold) => Some("30 min"),
            Target::World(World::TimeOfDay) => Some("the game's clock"),
            Target::World(World::DayLength) => Some("1.0x, the game's (2 h)"),
            Target::World(World::FieldOfView) => Some("1.00x, the game's"),
            Target::World(World::HideCursor) => Some("off"),
            Target::World(World::CrowdDensity | World::TrafficDensity) => Some("100%, the game's"),
            Target::RtTuning(RtKnob::Clarity) => Some("off"),
            Target::RtTuning(RtKnob::HighPlus) => Some("off"),
            Target::DualSense(knob) => Some(match knob {
                DsKnob::MenuQuiet => "on",
                DsKnob::Strength => "10",
                DsKnob::Comfort => "100%",
                DsKnob::HapticsVolume => "+8 dB",
                DsKnob::HapticsBoost | DsKnob::Turbulence => "off",
                DsKnob::HapticsSoftening => "off",
                DsKnob::MotorRumble | DsKnob::RumbleBoost => "100%",
                DsKnob::TriggerResistance | DsKnob::TriggerBuzz | DsKnob::SpeedLimiter => "on",
                DsKnob::ClassForce(_) | DsKnob::FootForce => "+0, the game's",
                DsKnob::BtHaptics => "on",
                DsKnob::BrakeClick | DsKnob::DebugLog | DsKnob::DebugPictures => "off",
            }),
        }
    }

    /// Whether it sets fields of the title's settings block (else it is one
    /// of the layer's own options).
    pub const fn in_block(self) -> bool {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } => true,
            Target::UpscalerScale
            | Target::OwnScale
            | Target::Reflex
            | Target::Upscaler
            | Target::Sharpening
            | Target::UpscalerAutoExposure
            | Target::HudPlacement
            | Target::HudScale
            | Target::Exposure
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::FirstPerson
            | Target::NvapiCvv
            | Target::Perf(_)
            | Target::Pad(_)
            | Target::Extra(_)
            | Target::Monitor
            | Target::MfgUnlock
            | Target::FrameCap
            | Target::FramePacing
            | Target::HdrTonemap { .. }
            | Target::VramLimit
            | Target::KeptTextures
            | Target::KeptAutoCap
            | Target::Launcher
            | Target::World(_)
            | Target::DualSense(_)
            | Target::RtTuning(_) => false,
        }
    }
}

/// The weather option's choices: the game's own, then base weathers (`apps/larp`
/// `weather_pick` finds each by the hash of its name, as the game's script natives do: with a
/// season chosen its `AM_<name>_<season>` version where the game has one, else the all-year
/// one). Values are indexes here, so new ones go at the end. The names are those whose hashes
/// are in build 1.0.2.1's list (Skodar, 2026-12-07).
pub const WEATHERS: &[Choice] = &[
    c("the game's", 0.0),
    c("sunny", 1.0),
    c("clouds", 2.0),
    c("overcast", 3.0),
    c("fog", 4.0),
    c("drizzle", 5.0),
    c("rain", 6.0),
    c("thunder", 7.0),
    c("thunderstorm", 8.0),
    c("hurricane", 9.0),
    c("sandstorm", 10.0),
    c("clear", 11.0),
    c("haze", 12.0),
    c("shower", 13.0),
    c("convection", 14.0),
    c("sea fog", 15.0),
    c("lightning", 16.0),
    c("tropical storm", 17.0),
    c("hail", 18.0),
];

/// The season option's choices. Build 1.0.2.1 has them as `AM_<name>_W`, `_Sp`, `_SU`, `_AU`.
pub const SEASONS: &[Choice] = &[c("the game's", 0.0), c("winter", 1.0), c("spring", 2.0), c("summer", 3.0), c("autumn", 4.0)];

/// The weather hold option's choices: minutes of play (paused or loading not counted); 0 until
/// Clear weather (or Weather set back to the game's) gives it back.
pub const HOLDS: &[Choice] = &[c("1 min", 1.0), c("5 min", 5.0), c("30 min", 30.0), c("1 hour", 60.0), c("until cleared", 0.0)];

/// [`HOLDS`]' default, in minutes.
pub const HOLD_DEFAULT: u32 = 30;

/// The game's own minute length the day length option multiplies, in ms (build 1.0.2.1: a
/// game minute every 5 s, 2 hours a day).
pub const GAME_MINUTE_MS: u32 = 5000;

/// The day length option's choices: the game's own day times the value.
pub const DAY_LENGTHS: &[Choice] = &[
    c("0.1x (12 min)", 0.1),
    c("0.2x (24 min)", 0.2),
    c("0.3x (36 min)", 0.3),
    c("0.4x (48 min)", 0.4),
    c("0.5x (1 h)", 0.5),
    c("0.6x (1 h 12 min)", 0.6),
    c("0.7x (1 h 24 min)", 0.7),
    c("0.8x (1 h 36 min)", 0.8),
    c("0.9x (1 h 48 min)", 0.9),
    c("1.0x (2 h)", 1.0),
    c("1.1x (2 h 12 min)", 1.1),
    c("1.2x (2 h 24 min)", 1.2),
    c("1.3x (2 h 36 min)", 1.3),
    c("1.4x (2 h 48 min)", 1.4),
    c("1.5x (3 h)", 1.5),
    c("1.6x (3 h 12 min)", 1.6),
    c("1.7x (3 h 24 min)", 1.7),
    c("1.8x (3 h 36 min)", 1.8),
    c("1.9x (3 h 48 min)", 1.9),
    c("2.0x (4 h)", 2.0),
];

/// The field of view option's choices: the game camera's own field of view times the value.
pub const FOVS: &[Choice] = &[
    c("0.70x", 0.70),
    c("0.75x", 0.75),
    c("0.80x", 0.80),
    c("0.85x", 0.85),
    c("0.90x", 0.90),
    c("0.95x", 0.95),
    c("1.00x", 1.00),
    c("1.05x", 1.05),
    c("1.10x", 1.10),
    c("1.15x", 1.15),
    c("1.20x", 1.20),
    c("1.25x", 1.25),
    c("1.30x", 1.30),
    c("1.35x", 1.35),
    c("1.40x", 1.40),
];

/// The crowd and traffic density options' choices: a share of the game's own density (vodka's
/// sliders, held here to 25-100%: nothing above the game's own pools).
pub const DENSITIES: &[Choice] = &[c("25%", 0.25), c("50%", 0.50), c("75%", 0.75), c("100%", 1.0)];

/// The time of day option's choices: the game's clock left alone, then each hour (value the
/// hour + 1).
pub const TIMES: &[Choice] = &[
    c("the game's clock", 0.0),
    c("00:00", 1.0),
    c("01:00", 2.0),
    c("02:00", 3.0),
    c("03:00", 4.0),
    c("04:00", 5.0),
    c("05:00", 6.0),
    c("06:00", 7.0),
    c("07:00", 8.0),
    c("08:00", 9.0),
    c("09:00", 10.0),
    c("10:00", 11.0),
    c("11:00", 12.0),
    c("12:00", 13.0),
    c("13:00", 14.0),
    c("14:00", 15.0),
    c("15:00", 16.0),
    c("16:00", 17.0),
    c("17:00", 18.0),
    c("18:00", 19.0),
    c("19:00", 20.0),
    c("20:00", 21.0),
    c("21:00", 22.0),
    c("22:00", 23.0),
    c("23:00", 24.0),
];

/// A size as one number, a [`Choice`]'s value for [`Target::OutputSize`]:
/// width x 65536 + height. Both sides are below 65536, so the number is
/// below 2^32 and an f64 holds it exactly; [`size_of`] gives the two back.
pub const fn size(width: u32, height: u32) -> f64 {
    (width as u64 * 65536 + height as u64) as f64
}

/// The width and the height of a number made by [`size`].
pub fn size_of(v: f64) -> (u32, u32) {
    let n = v as u64;
    ((n >> 16) as u32, (n & 0xFFFF) as u32)
}

/// When a changed value reaches the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// While it runs: the title does not list the field among those
    /// whose change needs a restart (`frame_settings_needs_restart_cmp`),
    /// and the change goes the way the title's own changes go (its
    /// settings manager's set, then its commit at the manager's update).
    Now,
    /// While it runs, by the title's frame reset: the title lists the
    /// field among those whose change it keeps apart
    /// (`frame_settings_needs_restart_cmp`). Its settings manager's set
    /// puts such a change into its restart-pending block and asks for a
    /// frame reset; at the next frame boundary the render thread commits
    /// the block, gives the alias pool back, runs the 48 callbacks that
    /// make the targets, pools and passes again from the current
    /// settings, and builds the pool anew (the frame reset).
    /// The change goes to the same set as one that takes
    /// effect at once.
    Reset,
    /// At the next start, for the reason given: the field's only reader
    /// runs once. An option declared so is given at the launch alone
    /// ([`Setting::at_launch`]).
    Start(&'static str),
    /// At the next start, for the reason given, as [`When::Start`]; but in
    /// the file and the menu (marked RESTART there): what reads it at the
    /// start reads the file's value.
    Restart(&'static str),
}

/// A page of the menu: the options of one topic ([`Setting::topic`]). The
/// file keeps its sections ([`Page`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Display,
    Upscaling,
    RayTracing,
    /// The title's own detail settings that belong to no other topic.
    Detail,
    FrameGeneration,
    Controller,
    /// A PlayStation pad's feedback: adaptive triggers, haptics, rumble, light bar (StrangerIX's page).
    DualSense,
    /// Skodar's creative in-game tools: weather, time of day, field of view, the cursor.
    World,
    PerfOverlay,
}

/// The topics in the menu's order.
pub const TOPICS: [Topic; 9] = [
    Topic::Display,
    Topic::Upscaling,
    Topic::RayTracing,
    Topic::Detail,
    Topic::FrameGeneration,
    Topic::Controller,
    Topic::DualSense,
    Topic::World,
    Topic::PerfOverlay,
];

impl Topic {
    /// The page's name in the menu's rail and title.
    pub const fn name(self) -> &'static str {
        match self {
            Topic::Display => "Display",
            Topic::Upscaling => "Upscaling",
            Topic::RayTracing => "Ray tracing",
            Topic::Detail => "Detail",
            Topic::FrameGeneration => "Frame generation",
            Topic::Controller => "Controller",
            Topic::DualSense => "DualSense",
            Topic::World => "World",
            Topic::PerfOverlay => "Performance overlay",
        }
    }

    /// The line beside the page's title.
    pub const fn hint(self) -> &'static str {
        match self {
            Topic::Display => "Output, frame pacing and the picture",
            Topic::Upscaling => "DLSS, Ray Reconstruction, FSR",
            Topic::RayTracing => "Console defaults; a value the consoles don't use asks first",
            Topic::Detail => "The game's own detail settings, most untested here",
            Topic::FrameGeneration => "Extra frames in between (not counted as game fps)",
            Topic::Controller => "Pads, prompts, rumble, mouse",
            Topic::DualSense => "Adaptive triggers, haptics, light bar; each row live",
            Topic::World => "Weather, time of day, field of view, crowds and traffic (game build 1.0.2.1)",
            Topic::PerfOverlay => "Move and size the panel (F1 or F9 shows it); the menus' colours",
        }
    }
}

/// The page of the menu and the section of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Fields whose effect was read in the title's code, and the layer's
    /// own option.
    Picture,
    /// Fields the title reads whose effect on this host is not known.
    Untested,
}

/// One value offered: its text in the file and the menu, and the number
/// stored (as the field's kind; for one of the layer's own options, as its
/// [`Target`] says).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub text: &'static str,
    pub value: f64,
}

/// One option: of the file and the menu, or given at the launch alone
/// ([`Setting::at_launch`]).
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// The file's key (ours, not the title's); the option's name in the log.
    pub key: &'static str,
    pub page: Page,
    pub label: &'static str,
    /// What it does, in one line.
    pub about: &'static str,
    pub target: Target,
    pub choices: &'static [Choice],
    pub when: When,
    /// An environment variable that sets the same thing and wins over
    /// the file.
    pub env: Option<&'static str>,
}

impl Setting {
    /// The menu page the option is on.
    pub fn topic(&self) -> Topic {
        match self.target {
            Target::Perf(_) => return Topic::PerfOverlay,
            Target::World(_) => return Topic::World,
            Target::DualSense(_)
            | Target::Pad(PadPart::Triggers | PadPart::TriggerStrength | PadPart::Haptics | PadPart::Lightbar) => {
                return Topic::DualSense;
            }
            Target::Pad(_) => return Topic::Controller,
            Target::Extra(_) => return Topic::Display,
            _ => {}
        }
        match self.key {
            "resolution" | "frame_rate" | "sync_interval" | "desired_fps" | "exposure" | "gamma" | "hud_placement" | "hud_scale"
            | "first_person" | "prepare_shaders" | "motion_blur" | "motion_blur_limit" | "motion_blur_scale" | "monitor" | "frame_cap"
            | "frame_pacing" => Topic::Display,
            "hdr_tonemap" | "hdr_peak_nits" | "hdr_game_nits" | "hdr_black_floor" | "hdr_highlights" | "hdr_shadows" | "hdr_contrast" | "hdr_saturation" | "hdr_vignette" => Topic::Display,
            "upscaler" | "upscaler_mode" | "upscaler_sharpening" | "upscaler_auto_exposure" | "scaling_mode" | "taa" | "sharpen_intensity"
            | "texture_detail" => {
                Topic::Upscaling
            }
            "rt_directional_shadows" | "rt_local_shadows" | "rt_lod_light_shadows" | "rt_dynamic_shadows" | "shadow_soft_shadows"
            | "bvh_quality" | "rt_clarity" | "gi_high_plus" => Topic::RayTracing,
            "frame_generation" | "frame_generator" | "reflex" | "dlss_mfg_unlock" => Topic::FrameGeneration,
            _ => Topic::Detail,
        }
    }

    /// Whether the option is given at the launch alone, by its environment
    /// variable: one the title takes only at its start ([`When::Start`]).
    /// It is in neither the file nor the menu, where a choice would do
    /// nothing until the game is started again; what starts the game names
    /// it.
    pub const fn at_launch(&self) -> bool {
        matches!(self.when, When::Start(_))
    }

    /// Whether the option is experimental: one of the title's raw fields ([`Page::Untested`], the file's
    /// `[untested]` group) or one of the layer's own not verified yet ([`UNVERIFIED`], labelled
    /// "(untested)"). F10 shows these rows in a developer's run alone (`LARP_DEV=1`); their values apply
    /// either way.
    pub fn experimental(&self) -> bool {
        self.page == Page::Untested || UNVERIFIED.contains(&self.key)
    }

    /// Every value of the option the title takes, the ones a player's run holds back included
    /// ([`HELD_BACK`]): what F10 offers and settings.ini takes in a developer's run (`LARP_DEV=1`,
    /// `larp_core::sense::locked`). Any other option's choices as they are.
    pub fn all_choices(&self) -> &'static [Choice] {
        HELD_BACK.iter().find(|&&(key, _)| key == self.key).map_or(self.choices, |&(_, all)| all)
    }
}

/// The layer's own options not verified yet (their labels say "(untested)"): experimental like the
/// untested group ([`Setting::experimental`]). One that is verified leaves this list and its label's mark.
const UNVERIFIED: &[&str] = &["gi_high_plus"];

/// An option given at the launch alone has a variable to be given by.
const _: () = {
    let mut i = 0;
    while i < SETTINGS.len() {
        assert!(!SETTINGS[i].at_launch() || SETTINGS[i].env.is_some());
        i += 1;
    }
};

const fn c(text: &'static str, value: f64) -> Choice {
    Choice { text, value }
}

/// The DualSense page's steps added in a vehicle, `+0` (the game's) first.
const VEHICLE_STEPS: &[Choice] = &[
    c("+0", 0.0),
    c("+1", 1.0),
    c("+2", 2.0),
    c("+3", 3.0),
    c("+4", 4.0),
    c("+5", 5.0),
    c("-1", -1.0),
    c("-2", -2.0),
    c("-3", -3.0),
    c("-4", -4.0),
];

const SWITCH: &[Choice] = &[c("off", 0.0), c("on", 1.0)];
/// The title's quality levels (its enum table 0x146D70D18 also has
/// Custom 4 and Special 5, which are not offered).
const QUALITY: &[Choice] = &[c("low", 0.0), c("medium", 1.0), c("high", 2.0), c("ultra", 3.0)];
/// The ray-tracing structures' levels with the title's tier 4 (`ultra+`: full-detail ray-tracing
/// meshes, wider near and detail ranges, 16/16 dynamic slices; PR #248 by sov87). Not verified
/// here yet; neither console's default, so F10 marks it ([`Mark`]).
const QUALITY_BVH: &[Choice] = &[c("low", 0.0), c("medium", 1.0), c("high", 2.0), c("ultra", 3.0), c("ultra+", 4.0)];
/// Low only: a player's run of the ray-traced sun and lamp shadows, as in 1.3 RC4 (1.3.1; the ray-tracing
/// structures too until 1.4). Settings files of older builds often hold Medium for them, which 1.3 took and which
/// cost about 12% fps; a value above Low is refused ("makes no sense") and runs the default.
const QUALITY_LOW_ONLY: &[Choice] = &[c("low", 0.0)];
/// The options a player's run holds to fewer values than the title takes, with the title's whole list,
/// which a developer's run (`LARP_DEV=1`) offers ([`Setting::all_choices`]).
/// The ray-tracing structures left this list in dilih-stable 1.4 (owner, 12-12: "use high bvh default"): they run the
/// console's own and offer the whole list.
const HELD_BACK: &[(&str, &[Choice])] = &[("rt_directional_shadows", QUALITY), ("rt_local_shadows", QUALITY)];

/// A known issue of a setting's values from `from` up (in the title's order: low 0 to ultra 3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnownIssue {
    pub from: f64,
    /// The issue or pull request (`#244`, `PR #248`); empty where none was filed.
    pub issue: &'static str,
    /// What players saw, in a few words.
    pub what: &'static str,
}

/// A setting whose default is the title's own for the console the run is told it is (`--console
/// series-s|series-x`, `larp_gpu::console`): the value the title puts in its settings block for its
/// device type (`larp_hle` xsystem's `ConsoleMode`), as its first settings apply carries it. Left at
/// default the title's own runs, but where larp ships its own default ([`ConsoleDefault::larp`], both
/// consoles): that is put in. A value written in settings.ini or chosen in F10 runs as written, any of
/// the title's whole list.
///
/// The two consoles' values here were read from the log's "the title's first settings apply" line
/// (`<key> <ours> (the title's <value>)`) and F10's "title (<value>)" of Series X runs (the harness,
/// 2026-12-05 to 12-10) and Series S runs (players' logs, 2026-12-08 to 12-10). `larp_hle::settings`
/// warns once where a run's title gives another value than its console's here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsoleDefault {
    pub key: &'static str,
    pub series_s: f64,
    pub series_x: f64,
    /// larp's own default in place of the title's, on either console (owner, 1.3): put in while the
    /// setting is left at default. `None`: the title's own runs.
    pub larp: Option<f64>,
    pub known: Option<KnownIssue>,
}

impl ConsoleDefault {
    /// The title's own value on Series S (`series_s`), else on Series X.
    pub const fn on(&self, series_s: bool) -> f64 {
        if series_s { self.series_s } else { self.series_x }
    }

    /// What runs left at default on Series S (`series_s`), else on Series X: larp's default where it
    /// has one, else the title's own.
    pub fn runs(&self, series_s: bool) -> f64 {
        self.larp.unwrap_or(self.on(series_s))
    }

    /// The value larp puts in over the title's own `title` while the setting is left at default: its
    /// own default where that is another value.
    pub fn over(&self, title: f64) -> Option<f64> {
        self.larp.filter(|ours| (ours - title).abs() > 1e-4)
    }

    /// The console tag F10 and the launcher put beside value `v` where the two consoles' defaults
    /// differ (owner, 1.3.4): `Series S` beside Series S's, `Series X` beside Series X's. None where both
    /// consoles use one value, or for a value neither uses (that is [`Self::mark`]'s).
    pub fn tag(&self, v: f64) -> Option<&'static str> {
        let same = |d: f64| (d - v).abs() < 1e-4;
        if (self.series_s - self.series_x).abs() < 1e-4 {
            return None;
        }
        if same(self.series_s) {
            Some("Series S")
        } else if same(self.series_x) {
            Some("Series X")
        } else {
            None
        }
    }

    /// What F10 marks beside value `v`: nothing for larp's default or either console's; a known issue
    /// where `v` is in its range; else [`Mark::NonConsole`].
    pub fn mark(&self, v: f64) -> Option<Mark> {
        let same = |d: f64| (d - v).abs() < 1e-4;
        if same(self.series_s) || same(self.series_x) || self.larp.is_some_and(same) {
            return None;
        }
        Some(match self.known {
            Some(k) if v > k.from - 1e-4 => Mark::Known(k),
            _ => Mark::NonConsole,
        })
    }
}

/// The settings whose default is the console's ([`ConsoleDefault`]): once held to fewer values by the
/// safe settings (1.3 RC1 to RC4.1), in 1.3 offering the title's whole list with these marks; since 1.3.1
/// sun and lamp shadows are Low alone again in a player's run ([`HELD_BACK`]; the ray-tracing structures too until
/// 1.4, which runs the console's own for them). One place for
/// "S default / X default / marked / known issue"; a row's about text says the same (a test checks).
pub const CONSOLE_DEFAULTS: &[ConsoleDefault] = &[
    // Ultra made the reflections full resolution: an 8 x 8 grid on cars and glass at 1440p and up, and
    // a division by zero in the reflections' constants (PR #248, sov87).
    ConsoleDefault {
        key: "global_illumination_quality",
        series_s: 1.0,
        series_x: 1.0,
        larp: None,
        known: Some(KnownIssue { from: 3.0, issue: "PR #248", what: "an 8 x 8 grid on cars and glass" }),
    },
    // The console's own (dilih-stable 1.4, owner 12-12: "use high bvh default"). larp's Low on both consoles from 1.3
    // to 1.3.3.
    ConsoleDefault { key: "bvh_quality", series_s: 0.0, series_x: 2.0, larp: None, known: None },
    // From Medium up the ray-traced sun shadows leave hair out; Low draws them from the cascades,
    // which have hair in them (owner, 2026-12-09). No issue was filed.
    ConsoleDefault {
        key: "rt_directional_shadows",
        series_s: 0.0,
        series_x: 0.0,
        larp: None,
        known: Some(KnownIssue { from: 1.0, issue: "", what: "hair casts no shadow in the sun" }),
    },
    // From Medium up, black 16 x 16 blocks where lamps cast shadows (#244, 1.3 playtest).
    ConsoleDefault {
        key: "rt_local_shadows",
        series_s: 0.0,
        series_x: 0.0,
        larp: None,
        known: Some(KnownIssue { from: 1.0, issue: "#244", what: "black 16 x 16 blocks in lamp shadows" }),
    },
    ConsoleDefault { key: "rt_lod_light_shadows", series_s: 0.0, series_x: 0.0, larp: None, known: None },
    ConsoleDefault { key: "rt_dynamic_shadows", series_s: 1.0, series_x: 1.0, larp: None, known: None },
    // Both consoles' own is High; larp's default is Low, the value dilih-stable is tested with (1.3 to 1.4,
    // and again from 1.4.1, owner 12-13: the defaults match the dilih bench). No known issue marked (owner 12-12).
    ConsoleDefault {
        key: "shadow_soft_shadows",
        series_s: 2.0,
        series_x: 2.0,
        larp: Some(0.0),
        known: None,
    },
];

/// What F10 puts beside a value of a setting with a console default ([`ConsoleDefault::mark`]). Not
/// "untested", which is [`Setting::experimental`]'s (rows hidden outside a developer's run).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mark {
    /// Neither Series S's nor Series X's default.
    NonConsole,
    /// Neither console's default, and players saw this issue with it.
    Known(KnownIssue),
}

impl Mark {
    /// The word beside the value in F10 (short: the value's room is narrow). No issue number (owner,
    /// 1.3.4): the description's [`Self::long`] names it.
    pub fn short(self) -> &'static str {
        match self {
            Mark::NonConsole => "non-console",
            Mark::Known(_) => "known issue",
        }
    }

    /// The question F10 asks before it applies value `value` (a choice's text) of the row `label` with this
    /// mark (owner, 1.3: "changing render settings will give a warning"); the launcher asks the same
    /// (`launcher/RenderMarks.cs`).
    pub fn warning(self, label: &str, value: &str) -> String {
        match self {
            Mark::NonConsole => format!("{label} {value}: not a console default. Apply anyway?"),
            // (No issue number, as the mark: owner, 1.3.4.)
            Mark::Known(k) => format!("{label} {value}: known issue, {}. Not a console default. Apply anyway?", k.what),
        }
    }

    /// The mark in words, for F10's description and the log.
    pub fn long(self) -> String {
        match self {
            Mark::NonConsole => "non-console: neither Series S's nor Series X's default".to_owned(),
            Mark::Known(k) if k.issue.is_empty() => format!("known issue: {}", k.what),
            Mark::Known(k) => format!("known issue {}: {}", k.issue, k.what),
        }
    }
}

/// The console defaults of setting `key`, if its default is the console's.
pub fn console_default(key: &str) -> Option<&'static ConsoleDefault> {
    CONSOLE_DEFAULTS.iter().find(|d| d.key == key)
}

/// F10's mark of value `v` of setting `key` ([`ConsoleDefault::mark`]); `None` for a setting without
/// console defaults.
pub fn mark(key: &str, v: f64) -> Option<Mark> {
    console_default(key)?.mark(v)
}

/// F10's console tag beside value `v` of setting `key` ([`ConsoleDefault::tag`]): `Series S` or
/// `Series X` where the consoles' defaults differ.
pub fn console_tag(key: &str, v: f64) -> Option<&'static str> {
    console_default(key)?.tag(v)
}

const fn field(at: usize, kind: Kind) -> Target {
    Target::Field { at, kind }
}

/// A field of the title's whose default is the console's ([`CONSOLE_DEFAULTS`]): on the menu's own pages
/// and the file's `[picture]`, with `choices` (the title's whole list, or a player's shorter one where
/// [`HELD_BACK`] has the whole).
const fn console_field(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    at: usize,
    kind: Kind,
    choices: &'static [Choice],
    when: When,
) -> Setting {
    Setting { key, page: Page::Picture, label, about, target: field(at, kind), choices, when, env: None }
}

const fn untested(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    at: usize,
    kind: Kind,
    choices: &'static [Choice],
    when: When,
) -> Setting {
    Setting { key, page: Page::Untested, label, about, target: field(at, kind), choices, when, env: None }
}

/// Every option: those of the file and the menu in their order there, and
/// the one given at the launch alone. Left out of the
/// title's graphics, advanced graphics and video parts: what the layer's
/// presentation decides on this host (adapter and output, the other
/// resolutions, refresh rate, the window, triple buffering) and the HDR
/// fields (the layer's swap chain is not an HDR one).
pub const SETTINGS: &[Setting] = &[
    Setting {
        key: "resolution",
        page: Page::Picture,
        label: "Resolution",
        about: "Output size the title renders at: its window, its back buffers and the targets sized from the output (the render size is a part of it). auto: this display's size. Any WxH works in the file (1440p, 4k too); odd sides are rounded (larp_hle::settings::resolution).",
        // Any size but the title's own five (these, the display's modes and
        // any `WxH` given, `larp_hle::settings::resolution`) is made the
        // title's own mode by `apps/larp` `ultrawide_output`.
        // video.resolutionFullscreen: frame_settings_fill_device_cfg copies
        // it into the device config and takes the mode of that size from
        // the title's own fixed list (these five sizes; one not in it
        // becomes a listed one there, while the frame resets take the
        // setting as it is). rdev_init makes the window and the back
        // buffers at the config's size, once; nothing makes the back
        // buffers again for a changed size.
        target: Target::OutputSize { width_at: 0x654, height_at: 0x658 },
        // The run's list is `resolution::setting`'s: auto's value is the
        // display's size, and the display's own modes join these.
        choices: &[
            c("auto", 0.0),
            c("7680x4320", size(7680, 4320)),
            c("7680x2160", size(7680, 2160)),
            c("5120x2880", size(5120, 2880)),
            c("5120x2160", size(5120, 2160)),
            c("3840x2400", size(3840, 2400)),
            c("3840x2160", size(3840, 2160)),
            c("5120x1440", size(5120, 1440)),
            c("3840x1600", size(3840, 1600)),
            c("3440x1440", size(3440, 1440)),
            c("2560x1600", size(2560, 1600)),
            c("3840x1080", size(3840, 1080)),
            c("2560x1440", size(2560, 1440)),
            c("2560x1080", size(2560, 1080)),
            c("1920x1200", size(1920, 1200)),
            c("1920x1080", size(1920, 1080)),
            c("1664x936", size(1664, 936)),
            c("1280x720", size(1280, 720)),
        ],
        when: When::Restart("the title makes its window and back buffers at this size once, at start"),
        env: Some("LARP_RESOLUTION"),
    },
    Setting {
        key: "frame_rate",
        page: Page::Picture,
        label: "Frame-rate cap",
        about: "Only with Frame pacing at cap: the frames a second the game is held to, the frame interval the title asks for and the least step of its game clock. The console's are 30, 40 and 60; above 60 the layer's clock runs at the cap (the log's \"frame interval\" lines show it). With pacing off (the default) or smooth there is no frame-rate cap: the title's is put at 300 and this value is kept for cap. frame_cap can still hold the shown pictures under the refresh with either.",
        // video.frameRateLimit: frame_settings_apply_display_q makes the
        // target interval and the game timer's least step from it at
        // every apply. The title's interval table stops at its display
        // mode's refresh: above 60 the layer's clock (larp_gpu::frame)
        // takes the cap itself.
        target: field(0x660, Kind::U32),
        choices: &[
            c("30", 30.0),
            c("40", 40.0),
            c("60", 60.0),
            c("72", 72.0),
            c("90", 90.0),
            c("100", 100.0),
            c("120", 120.0),
            c("144", 144.0),
            c("165", 165.0),
            c("180", 180.0),
            c("240", 240.0),
            c("300", 300.0),
        ],
        when: When::Now,
        env: Some("LARP_FRAME_RATE"),
    },
    Setting {
        key: "upscaler",
        page: Page::Picture,
        label: "Upscaler",
        about: "What upscales the picture: NVIDIA DLSS, or AMD FSR (FSR 4 on the AMD cards that have it, else FSR 3.1), in place of the title's own; off: the game's own anti-aliasing (TAA) at Render scale (upscaler off), 1/1 native, two thirds by default. dlss-rr: DLSS Ray Reconstruction (denoises and upscales from the G-buffer's guides; Super Resolution stands in where they or the camera are missing). DLSS and dlss-rr on a card without them (AMD, Intel) give FSR. DLSS's model is chosen by card: the transformer (preset M, K for DLAA) on RTX 40/50, the lighter CNN (preset E) on RTX 20/30; LARP_DLSS_PRESET picks one. dittosr: DittoSR (its folder dittosr beside larp.exe, or LARP_DITTOSR_PATH; not shipped with larp).",
        target: Target::Upscaler,
        choices: &[c("off", 0.0), c("dlss", 1.0), c("fsr", 2.0), c("dlss-rr", 3.0), c("dittosr", 4.0)],
        when: When::Reset,
        env: Some("LARP_UPSCALER"),
    },
    Setting {
        key: "upscaler_mode",
        page: Page::Picture,
        label: "Upscaler mode",
        about: "Render size while DLSS or FSR upscales, each side as a part of the output's: DLAA 1.0 (the output's size, anti-aliasing only), quality 0.667, balanced 0.58, performance 0.5, ultra performance 0.333, to the nearest multiple of 16 pixels.",
        target: Target::UpscalerScale,
        choices: &[
            c("dlaa", 1.0),
            c("ultra quality", 0.77),
            c("quality", 2.0 / 3.0),
            c("balanced", 0.58),
            c("performance", 0.5),
            c("ultra performance", 1.0 / 3.0),
        ],
        when: When::Reset,
        env: Some("LARP_UPSCALER_SCALE"),
    },
    Setting {
        key: "upscaler_sharpening",
        page: Page::Picture,
        label: "Upscaler sharpening",
        about: "Sharpening of the upscaled picture: FSR's own under FSR, NVIDIA Image Scaling's under DLSS and on the game's own anti-aliasing (TAA) with Upscaler off. The title's own sharpening never runs with an upscaler.",
        target: Target::Sharpening,
        choices: &[
            c("off", 0.0),
            c("0.1", 0.1),
            c("0.2", 0.2),
            c("0.3", 0.3),
            c("0.4", 0.4),
            c("0.5", 0.5),
            c("0.6", 0.6),
            c("0.7", 0.7),
            c("0.8", 0.8),
            c("0.9", 0.9),
            c("1", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SHARPENING"),
    },
    Setting {
        key: "upscaler_auto_exposure",
        page: Page::Picture,
        label: "Upscaler auto exposure",
        about: "The upscaler (DLSS, Ray Reconstruction, FSR) measures the picture's brightness itself instead of using the game's exposure. Off (default): the game's exposure, no brightness pumping at night. On: the old way.",
        target: Target::UpscalerAutoExposure,
        choices: SWITCH,
        when: When::Restart("read once, at the upscaler's first frame"),
        env: Some("LARP_UPSCALER_AUTO_EXPOSURE"),
    },
    Setting {
        key: "hud_placement",
        page: Page::Picture,
        label: "HUD placement",
        about: "Experimental radar placement on native ultrawide output.",
        target: Target::HudPlacement,
        choices: &[c("centered", 0.0), c("screen edges", 1.0)],
        when: When::Now,
        env: Some("LARP_HUD_PLACEMENT"),
    },
    Setting {
        key: "hud_scale",
        page: Page::Picture,
        label: "HUD scale",
        about: "Experimental radar size, anchored at the bottom left.",
        target: Target::HudScale,
        choices: &[c("50%", 0.5), c("75%", 0.75), c("100%", 1.0), c("125%", 1.25), c("150%", 1.5)],
        when: When::Now,
        env: Some("LARP_HUD_SCALE"),
    },
    Setting {
        key: "exposure",
        page: Page::Picture,
        label: "Exposure (EV)",
        about: "Live brightness offset in EV for the finished picture (-2.0 to +2.0 EV). Works immediately without restarting.",
        target: Target::Exposure,
        choices: &[
            c("-2.0", -2.0),
            c("-1.5", -1.5),
            c("-1.0", -1.0),
            c("-0.75", -0.75),
            c("-0.5", -0.5),
            c("-0.25", -0.25),
            c("0.0", 0.0),
            c("+0.25", 0.25),
            c("+0.5", 0.5),
            c("+0.75", 0.75),
            c("+1.0", 1.0),
            c("+1.5", 1.5),
            c("+2.0", 2.0),
        ],
        when: When::Now,
        env: Some("LARP_EXPOSURE"),
    },
    Setting {
        key: "frame_generation",
        page: Page::Picture,
        label: "Frame generation",
        about: "Total pictures per game frame, including the original. For 5x or 6x set LARP_FG_PRESENT_QUEUE=1 before starting and choose DLSS on an RTX 50 card with native NGX and a compatible driver and model. The menu shows these rates only when supported. Skodar, Streamline and MVFG go up to 4x. FSR and DittoSR go up to 2x. The card may limit the rate further, including 2x on cards under 10 GB. Works with DLSS, FSR or the game's TAA. Frame pacing smooth can help at low base rates.",
        target: Target::FrameGeneration,
        choices: &[c("off", 0.0), c("2x", 1.0), c("3x", 2.0), c("4x", 3.0), c("5x", 4.0), c("6x", 5.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATION"),
    },
    Setting {
        key: "frame_generator",
        page: Page::Picture,
        label: "Frame generator",
        about: "What generates the pictures between the title's frames. skodar: NVIDIA's DLSS frame generation through Streamline, whose swap chain shows and paces the frames (RTX 40 and 50, as Streamline checks the card; Streamline's files in the streamline folder; taken at the next start); the default where it runs. dlss: NVIDIA's DLSS frame generation shown and paced by the layer, through NGX (or through NVIDIA Streamline with LARP_FG_BACKEND=streamline); RTX 40 and 50 cards, and RTX 20/30 with the MFG Unlocker loaded. fsr: AMD's (any card, 2x). mvfg: the layer's own from the title's motion vectors (any card, up to 4x). ditto: DittoSR's. Each works with either upscaler; skodar or dlss where it is not there gives the default's.",
        target: Target::FrameGenerator,
        choices: &[c("dlss", 1.0), c("fsr", 2.0), c("mvfg", 3.0), c("ditto", 4.0), c("skodar", 5.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATOR"),
    },
    Setting {
        key: "rt_clarity",
        page: Page::Picture,
        label: "RT denoiser clarity",
        about: "How the game's ray-traced reflections and global illumination (GI) are cleaned up, changed live. Default: off. off: the game's own (long GI history: light trails behind moving things for seconds indoors). crisp: for DLSS and DLSS Ray Reconstruction alike: a light two-pass reflection filter, shorter reflection and GI history, 1.5x reflection range, GI probe updates 1x12 (the game's 1x8). gi: crisp's GI part alone (shorter GI probe and cache history, GI probe updates 1x12), the reflections the game's own: to tell GI history from the reflection changes. max: for fast cards: one reflection filter pass, 3x reflection range, the shortest GI history, GI probe updates 3x24 (nine times the game's), softer lamp shadow blends. raw: the game's reflection denoiser off, one sample straight to DLSS Ray Reconstruction; only while Ray Reconstruction runs, crisp otherwise. auto: raw while Ray Reconstruction runs, else crisp. The values are written again each frame wherever the game's time of day, weather or a scene changed them. Each address is checked first; the hooks are placed at the start (always, unless LARP_RT_Q3_NAN_GUARD=0 and nothing here is asked).",
        target: Target::RtTuning(RtKnob::Clarity),
        choices: &[c("off", 0.0), c("crisp", 1.0), c("gi", 3.0), c("max", 4.0), c("raw", 2.0), c("auto", 5.0)],
        when: When::Now,
        env: Some("LARP_RT_CLARITY"),
    },
    Setting {
        key: "gi_high_plus",
        page: Page::Picture,
        label: "GI High+ (untested)",
        about: "PR #282 (Ultra RT 2.0), not yet verified: global illumination High with two of Ultra's upgrades (longer screen-space reflection march, 24 -> 32 steps; twice the GI probe atlas, 16 -> 32), keeping High's half-resolution reflections and High's roughness cutoff (the earlier form also raised that, which drew bright 16 x 16 squares on glossy car paint). Only with global illumination at High. Each address is checked first.",
        target: Target::RtTuning(RtKnob::HighPlus),
        choices: SWITCH,
        when: When::Restart("the game reads its ray-tracing quality table at its frame reset; the hook is placed at the start"),
        env: Some("LARP_GI_HIGH_PLUS"),
    },
    Setting {
        key: "dlss_mfg_unlock",
        page: Page::Picture,
        label: "RTX 40: DLSS 3x and 4x",
        about: "Lets DLSS frame generation make 3x and 4x on RTX 40 cards, through Streamline or Skodar: NVIDIA's model and Streamline are changed in memory, never on disk, and nothing changes where their versions do not match. RTX 40 has no hardware frame pacing past 2x; RTX 50 has 3x and 4x already, RTX 20/30 make 2x at most, so the row shows on RTX 40 cards alone. Not needed with the MFG Unlocker loaded. Taken at the next start (CNF's larp, after dashdogy's MFG Unlocker).",
        target: Target::MfgUnlock,
        choices: SWITCH,
        when: When::Restart("Streamline's maximum is read at its start"),
        env: Some("LARP_DLSSG_UNLOCK"),
    },
    Setting {
        key: "reflex",
        page: Page::Picture,
        label: "NVIDIA Reflex",
        about: "The driver starts each frame's game tick as late as the card can take the frame, so what the pad does shows sooner. Boost also holds the card at its highest clock. NVIDIA cards.",
        target: Target::Reflex,
        choices: &[c("off", 0.0), c("on", 1.0), c("boost", 2.0)],
        when: When::Now,
        env: Some("LARP_REFLEX"),
    },
    Setting {
        key: "texture_detail",
        page: Page::Picture,
        label: "Texture detail",
        about: "Streamed textures one or two levels coarser than the title asks for, at every distance: each level down takes about three quarters off the nearest textures' memory on the card. For a card whose memory fills (the VRAM row of the performance panel, F1 or F9).",
        target: Target::TextureDetail,
        choices: &[c("full", 0.0), c("1 level down", 1.0), c("2 levels down", 2.0)],
        when: When::Now,
        env: Some("LARP_TEXTURE_DETAIL"),
    },
    Setting {
        key: "first_person",
        page: Page::Picture,
        label: "First-person view",
        about: "The view from the character's eyes, on foot and driving (the title has it, no control of its reaches it). F7 switches it too (LARP_FIRST_PERSON_KEY names another key, or off). Game build 1.0.2.1 only.",
        target: Target::FirstPerson,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FIRST_PERSON"),
    },
    Setting {
        key: "first_person_fov",
        page: Page::Picture,
        label: "First-person field of view",
        about: "The first-person camera's horizontal field of view, in degrees at 16:9 (wider screens see more at the sides); aiming and sprinting zoom keep their share of it. game leaves the game's own. Game build 1.0.2.1 only (larpcity/larp #1871 by reqlay).",
        target: Target::Extra(Extra::FirstPersonFov),
        choices: &[
            c("game", 0.0),
            c("70", 70.0),
            c("75", 75.0),
            c("80", 80.0),
            c("85", 85.0),
            c("90", 90.0),
            c("95", 95.0),
            c("100", 100.0),
            c("105", 105.0),
            c("110", 110.0),
            c("115", 115.0),
            c("120", 120.0),
        ],
        when: When::Now,
        env: Some("LARP_FIRST_PERSON_FOV"),
    },
    Setting {
        key: "exit_game",
        page: Page::Picture,
        label: "Exit Game in the pause menu",
        about: "Pause, Game shows the game's own Exit item (hidden on consoles); after its Quit Game warning the game closes to the desktop as the window's close button closes it, instead of loading the last save. On by default; off leaves the game's own pause menu. Game build 1.0.2.1 only (larpcity/larp #613 by muhammed-aksoy).",
        target: Target::Extra(Extra::ExitGame),
        choices: SWITCH,
        when: When::Restart("the pause menu's hook is placed once, at the start"),
        env: Some("LARP_EXIT_GAME"),
    },
    Setting {
        key: "game_language",
        page: Page::Picture,
        label: "Game language",
        about: "The language of the game's text and subtitles: the locale it is given where it asks for the user's (auto: Windows' language, as before). Taken at the next start. From skuza-oss/vodka 0.5.5.",
        target: Target::Extra(Extra::GameLanguage),
        choices: &[
            c("auto", 0.0),
            c("en-US", 1.0),
            c("fr-FR", 2.0),
            c("de-DE", 3.0),
            c("it-IT", 4.0),
            c("es-ES", 5.0),
            c("es-MX", 6.0),
            c("pt-BR", 7.0),
            c("pt-PT", 8.0),
            c("ru-RU", 9.0),
            c("pl-PL", 10.0),
            c("ko-KR", 11.0),
            c("zh-CN", 12.0),
            c("zh-TW", 13.0),
        ],
        when: When::Restart("the game asks for its language once, at the start"),
        env: Some("LARP_GAME_LANGUAGE"),
    },
    // The World page (Skodar's creative in-game tools, from his larp-dilih 1.2.2).
    Setting {
        key: "season",
        page: Page::Picture,
        label: "Season",
        about: "Which season's version of the Weather choice below is set (the game has winter, spring, summer and autumn versions of most weathers; winter has no rain, clouds or thunder, and none has snow). A weather a season does not have is set in its all-year version. The game's own: the version the game's own lookup gives. Game build 1.0.2.1 only.",
        target: Target::World(World::Season),
        choices: SEASONS,
        when: When::Now,
        env: Some("LARP_WEATHER_SEASON"),
    },
    Setting {
        key: "weather",
        page: Page::Picture,
        label: "Weather",
        about: "Sets the weather now, in the Season above's version, and keeps it, the way the game's own scripts do (set weather now, persist); the game's own gives it back to the game's cycle. A mission's or cutscene's own weather is left alone and yours comes back after it; one let go by an add-on or script is set again once a weather or season is chosen again. Game build 1.0.2.1 only.",
        target: Target::World(World::Weather),
        choices: WEATHERS,
        when: When::Now,
        env: Some("LARP_WEATHER_SET"),
    },
    Setting {
        key: "weather_hold",
        page: Page::Picture,
        label: "Weather lasts",
        about: "How long the Weather choice is held before the game's own weather cycle takes over again (minutes of play; paused or loading does not count). Until cleared: held until Clear weather below (or Weather set back to the game's). Choosing a weather or season again starts it again; Clear weather gives it back at once.",
        target: Target::World(World::WeatherHold),
        choices: HOLDS,
        when: When::Now,
        env: Some("LARP_WEATHER_HOLD"),
    },
    Setting {
        key: "time_of_day",
        page: Page::Picture,
        label: "Time of day",
        about: "Sets the in-game clock to the hour chosen, the way the game's own scripts do (set clock time); the clock runs on from there. Chosen before a save loads, it is set again once the load has set its own time. A mission or cutscene may set its own time. Game build 1.0.2.1 only.",
        target: Target::World(World::TimeOfDay),
        choices: TIMES,
        when: When::Now,
        env: Some("LARP_TIME_OF_DAY"),
    },
    Setting {
        key: "day_length",
        page: Page::Picture,
        label: "Day length",
        about: "How long an in-game day lasts, as a multiple of the game's own 2 hours (a game minute every 5 s): below 1x days pass faster, above slower. Set through the game's own minute length (as its scripts set it). A mission or script that sets its own is left alone; yours comes back when the game's own is back (a save load too). Game build 1.0.2.1 only.",
        target: Target::World(World::DayLength),
        choices: DAY_LENGTHS,
        when: When::Now,
        env: Some("LARP_DAY_LENGTH"),
    },
    Setting {
        key: "field_of_view",
        page: Page::Picture,
        label: "Field of view",
        about: "The game camera's field of view, as a multiple of what the game asks for at each moment, so aiming, driving and cutscene zooms still work as the game made them: above 1x you see more around you, below less. Third person and first person alike (on top of First-person field of view). Never made wider than 75 degrees up and down (about 107 across at 16:9): wider, the picture warps toward the edges. Game build 1.0.2.1 only.",
        target: Target::World(World::FieldOfView),
        choices: FOVS,
        when: When::Now,
        env: Some("LARP_FIELD_OF_VIEW"),
    },
    Setting {
        key: "hide_cursor",
        page: Page::Picture,
        label: "Hide cursor",
        about: "The mouse cursor is never shown over the game's window: not in the game's menus, its map or this menu either (they still answer the mouse, only the pointer is not drawn). For screenshots and clips. Alt+Tab or moving out of the window shows it as usual.",
        target: Target::World(World::HideCursor),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_HIDE_CURSOR"),
    },
    // Crowd and traffic density (vodka by skuza-oss, 225e47f; issue #340).
    Setting {
        key: "crowd_density",
        page: Page::Picture,
        label: "Crowd density",
        about: "How many people the game spawns around you, as a share of its own: the people walking the streets and those in scenes (sitting, working, standing about). It scales the game's ambient population: people a mission places are not scaled. It shows as people spawn and leave, so a street thins out over some seconds. 100% is the game's own and places no hook; a start with a lower value places it, and from then on a change here takes effect at once. Game build 1.0.2.1 only.",
        target: Target::World(World::CrowdDensity),
        choices: DENSITIES,
        when: When::Now,
        env: Some("LARP_CROWD_DENSITY"),
    },
    Setting {
        key: "traffic_density",
        page: Page::Picture,
        label: "Traffic density",
        about: "How many vehicles the game spawns around you, as a share of its own: the traffic on the roads and the parked cars. It scales the game's ambient population: vehicles a mission places are not scaled. It shows as vehicles spawn and leave. 100% is the game's own and places no hook; a start with a lower value places it, and from then on a change here takes effect at once. Game build 1.0.2.1 only.",
        target: Target::World(World::TrafficDensity),
        choices: DENSITIES,
        when: When::Now,
        env: Some("LARP_TRAFFIC_DENSITY"),
    },
    Setting {
        key: "frame_cap",
        page: Page::Picture,
        label: "Pictures-shown cap",
        about: "The layer's cap on the pictures the screen shows a second, frame generation's included, with either frame pacing (with pacing at cap the Frame-rate cap above holds the game's frames too): off; auto, just under the monitor's refresh (144 Hz: 138) so variable refresh (G-SYNC, FreeSync) stays in its range; or a number. LARP_FRAME_CAP also takes any number from 30 to 360 (larp-frontier).",
        target: Target::FrameCap,
        choices: &[
            c("off", 0.0),
            c("auto", 1.0),
            c("60", 60.0),
            c("90", 90.0),
            c("120", 120.0),
            c("138", 138.0),
            c("144", 144.0),
            c("165", 165.0),
            c("225", 225.0),
            c("240", 240.0),
        ],
        when: When::Restart("read once, at the first present"),
        env: Some("LARP_FRAME_CAP"),
    },
    Setting {
        key: "frame_pacing",
        page: Page::Picture,
        label: "Frame pacing",
        about: "off (the default): no frame-rate cap and no smoothing, the game runs as fast as it can and each frame shows as soon as it is ready. smooth: no frame-rate cap either; a frame that comes out clearly quicker than the last ones (under 0.92 of their median) is held a little (a tenth of that median at most), so frame times stay even. cap: the game's frames held to the Frame-rate cap, at even steps of it (what the benches use). The pictures-shown cap holds with any of them.",
        target: Target::FramePacing,
        choices: &[c("off", 2.0), c("smooth", 1.0), c("cap", 0.0)],
        when: When::Restart("read once, at the start"),
        env: Some("LARP_FRAME_PACING"),
    },
    Setting {
        key: "hdr_tonemap",
        page: Page::Picture,
        label: "HDR tone mapper",
        about: "Tone mapping and grading of the game's HDR scene before its HUD (hdr-larp's, after RenoDX; built in). RenoDRT is the reference; game keeps the game's own curve with the grading below; off leaves the game's picture untouched. Only with HDR on. Its shaders are read once, at the start: turned on from off it takes effect at the next start (marked RESTART then); in a run that started with one, another tone mapper, off, and the rows below change at once (larp-frontier).",
        target: Target::HdrTonemap { field: 0 },
        choices: &[c("off", -1.0), c("game", 0.0), c("renodrt", 1.0), c("aces", 2.0), c("dice", 3.0), c("reinhard", 4.0)],
        // At once where the run read the tone mapping's shaders, else at the next start
        // (`larp_hle::settings`, `larp_gpu::tonemap::shaders_read`).
        when: When::Now,
        env: Some("LARP_HDR_TONEMAP"),
    },
    Setting {
        key: "hdr_peak_nits",
        page: Page::Picture,
        label: "HDR tone mapper peak",
        about: "The brightest the tone mapper lets highlights go, in nits; display: what Windows reports for the monitor (or LARP_HDR_MAX_NITS). Run Windows HDR Calibration for it to be right.",
        target: Target::HdrTonemap { field: 1 },
        choices: &[c("display", 0.0), c("400", 400.0), c("600", 600.0), c("800", 800.0), c("1000", 1000.0), c("1500", 1500.0), c("2000", 2000.0), c("4000", 4000.0)],
        when: When::Now,
        env: Some("LARP_HDR_PEAK_NITS"),
    },
    Setting {
        key: "hdr_game_nits",
        page: Page::Picture,
        label: "HDR scene paper white",
        about: "How bright the scene's white is, in nits (203 the reference). The HUD's own is LARP_HDR_PAPER_WHITE.",
        target: Target::HdrTonemap { field: 2 },
        choices: &[c("150", 150.0), c("175", 175.0), c("203", 203.0), c("250", 250.0), c("300", 300.0)],
        when: When::Now,
        env: Some("LARP_HDR_GAME_NITS"),
    },
    Setting {
        key: "hdr_black_floor",
        page: Page::Picture,
        label: "HDR black floor",
        about: "Lowers raised blacks toward true black without crushing shadows (OLEDs: 0.05 to 0.2).",
        target: Target::HdrTonemap { field: 11 },
        choices: &[c("0", 0.0), c("0.05", 0.05), c("0.1", 0.1), c("0.15", 0.15), c("0.2", 0.2), c("0.3", 0.3)],
        when: When::Now,
        env: Some("LARP_HDR_FLARE"),
    },
    Setting {
        key: "hdr_highlights",
        page: Page::Picture,
        label: "HDR highlights",
        about: "Highlight gain (1 neutral).",
        target: Target::HdrTonemap { field: 5 },
        choices: &[c("0.5", 0.5), c("0.75", 0.75), c("0.9", 0.9), c("1", 1.0), c("1.1", 1.1), c("1.25", 1.25), c("1.5", 1.5)],
        when: When::Now,
        env: Some("LARP_HDR_HIGHLIGHTS"),
    },
    Setting {
        key: "hdr_shadows",
        page: Page::Picture,
        label: "HDR shadows",
        about: "Shadow lift or depth (1 neutral).",
        target: Target::HdrTonemap { field: 6 },
        choices: &[c("0.5", 0.5), c("0.75", 0.75), c("0.9", 0.9), c("1", 1.0), c("1.1", 1.1), c("1.25", 1.25), c("1.5", 1.5)],
        when: When::Now,
        env: Some("LARP_HDR_SHADOWS"),
    },
    Setting {
        key: "hdr_contrast",
        page: Page::Picture,
        label: "HDR contrast",
        about: "Contrast around mid grey (1 neutral).",
        target: Target::HdrTonemap { field: 7 },
        choices: &[c("0.75", 0.75), c("0.9", 0.9), c("1", 1.0), c("1.1", 1.1), c("1.25", 1.25)],
        when: When::Now,
        env: Some("LARP_HDR_CONTRAST"),
    },
    Setting {
        key: "hdr_saturation",
        page: Page::Picture,
        label: "HDR saturation",
        about: "Global saturation (1 neutral).",
        target: Target::HdrTonemap { field: 8 },
        choices: &[c("0.75", 0.75), c("0.9", 0.9), c("1", 1.0), c("1.1", 1.1), c("1.25", 1.25)],
        when: When::Now,
        env: Some("LARP_HDR_SATURATION"),
    },
    Setting {
        key: "hdr_vignette",
        page: Page::Picture,
        label: "HDR vignette",
        about: "The game's vignette in the tone mapped picture: 0 removed (hdr-larp's reference), 1 as the game draws it.",
        target: Target::HdrTonemap { field: 14 },
        choices: &[c("0", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_HDR_VIGNETTE"),
    },
    Setting {
        key: "vram_limit",
        page: Page::Picture,
        label: "Video memory limit",
        about: "Keeps larp under a share of the card's own memory: its kept textures and pools stay under it, leaving room for OBS, a browser or a second program. Off: the budget Windows gives. Taken at once; Windows' budget still holds where it is lower, and the memory watch may hold it lower for a while. The game's own streaming is not changed (larp-frontier).",
        target: Target::VramLimit,
        choices: &[c("off", 0.0), c("90%", 90.0), c("85%", 85.0), c("80%", 80.0), c("75%", 75.0), c("70%", 70.0), c("65%", 65.0), c("60%", 60.0), c("55%", 55.0), c("50%", 50.0)],
        when: When::Now,
        env: Some("LARP_CARD_BUDGET_PERCENT"),
    },
    Setting {
        key: "kept_textures",
        page: Page::Picture,
        label: "Kept texture cache",
        about: "The most video memory the cache of texture detail the game let go may keep. By default a 24th of the target (128 MB to 1 GB), on every card. Taken at the next start (DelusionFix 1.6.0, larp-frontier).",
        target: Target::KeptTextures,
        choices: &[c("2 GB", 2048.0), c("4 GB", 4096.0), c("8 GB", 8192.0), c("16 GB", 16384.0)],
        when: When::Restart("read once, at the first trim"),
        env: Some("LARP_KEPT_MAX_MB"),
    },
    Setting {
        key: "kept_auto_cap",
        page: Page::Picture,
        label: "Automatic kept texture cap",
        about: "The texture cache is capped by default (a 24th of the target, 128 MB to 1 GB) so it does not crowd out what the game streams nor grow for hours on large cards; off keeps as much as the budget leaves. Taken at the next start (larp-frontier).",
        target: Target::KeptAutoCap,
        choices: SWITCH,
        when: When::Restart("read once, at the first trim"),
        env: Some("LARP_KEPT_AUTO_CAP"),
    },
    Setting {
        key: "monitor",
        page: Page::Picture,
        label: "Monitor",
        about: "The monitor the game's window opens on, in its middle: primary (where Windows puts it), or its number in Windows' order (Settings > System > Display). LARP_MONITOR also takes a device name such as \\\\.\\DISPLAY2.",
        target: Target::Monitor,
        choices: &[c("primary", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)],
        when: When::Restart("the window is made once, at the start"),
        env: Some("LARP_MONITOR"),
    },
    Setting {
        key: "prepare_shaders",
        page: Page::Picture,
        label: "Prepare shaders before play",
        about: "The launcher's Play first makes the game's shaders and pipelines with the game closed, on every core, so the game does not stutter making them. Auto: only when something changed (first install, a larp, game or driver update, new pipelines the last session used). On: a full check at every Play. Off: the game makes them itself while it plays.",
        target: Target::Launcher,
        choices: &[c("auto", 0.0), c("on", 1.0), c("off", 2.0)],
        when: When::Restart("the launcher reads it at the next Play"),
        env: None,
    },
    Setting {
        key: "button_prompts",
        page: Page::Picture,
        label: "Button prompts",
        about: "The button pictures in the game's prompts: auto follows the device you use, keyboard keys with mouse and keyboard, the pad's buttons with a controller (PlayStation symbols for a DualSense or DualShock 4, else Xbox's), in each menu or HUD part loaded after the switch; xbox, playstation and keys always show those (keys: the keys controls.ini, or bindings.ini, binds).",
        target: Target::Pad(PadPart::Prompts),
        choices: &[c("auto", 0.0), c("xbox", 1.0), c("playstation", 2.0), c("keys", 3.0)],
        when: When::Restart("the title loads its button pictures once, at start"),
        env: Some("LARP_PROMPTS"),
    },
    Setting {
        key: "ds_triggers",
        page: Page::Picture,
        label: "Adaptive triggers",
        about: "A DualSense's adaptive triggers carry the game's effects (the PlayStation version's resistance and trigger rumble). By default on while a DualSense is connected, also one plugged in or woken after the start.",
        target: Target::Pad(PadPart::Triggers),
        choices: &[c("on", 1.0), c("off", 0.0)],
        when: When::Restart("read once, when the pads are first opened"),
        env: Some("LARP_DS_TRIGGERS"),
    },
    Setting {
        key: "pad_rumble",
        page: Page::Picture,
        label: "Rumble",
        about: "The controller's vibration motors (a DualSense's and DualShock 4's too). Off keeps every pad still. While the game is not the window in front the motors stop.",
        target: Target::Pad(PadPart::Rumble),
        choices: &[c("on", 1.0), c("off", 0.0)],
        when: When::Restart("read once, when the pads are first opened"),
        env: Some("LARP_RUMBLE"),
    },
    Setting {
        key: "ds_trigger_strength",
        page: Page::Picture,
        label: "Trigger strength",
        about: "How hard a DualSense's adaptive triggers push back: the game's own strength, or three quarters, half or a quarter of it. Every effect stays, only weaker.",
        target: Target::Pad(PadPart::TriggerStrength),
        choices: &[c("100%", 100.0), c("75%", 75.0), c("50%", 50.0), c("25%", 25.0)],
        when: When::Restart("read once, when the pads are first opened"),
        env: Some("LARP_DS_TRIGGER_STRENGTH"),
    },
    Setting {
        key: "ds_haptics",
        page: Page::Picture,
        label: "Haptics",
        about: "A DualSense on USB plays the PlayStation version's haptic effects on its actuators (the game's PadHaptics sounds, through the controller's audio device). On by default; without a DualSense it does nothing. Bluetooth has no such device: there Haptics over Bluetooth (test) sends them in the pad's own reports.",
        target: Target::Pad(PadPart::Haptics),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Restart("hooked once, at the start"),
        env: Some("LARP_DS_HAPTICS"),
    },
    Setting {
        key: "ds_bt_haptics",
        page: Page::Picture,
        label: "Haptics over Bluetooth (test)",
        about: "With Haptics on, a DualSense on Bluetooth gets the haptic effects too, sent as a PS5 sends them (sound samples in the pad's own reports, 3000 a second), with the same volume, boost, softening, strength and comfort. A test, on by default (off: the motors only): say how it feels. Over USB the audio device plays them as before.",
        target: Target::DualSense(DsKnob::BtHaptics),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_BT_HAPTICS"),
    },
    Setting {
        key: "ds_lightbar",
        page: Page::Picture,
        label: "Light bar",
        about: "The light bar of a DualSense or DualShock 4: by default the game's colours (the PlayStation version's magenta, police red and blue) while a PlayStation pad is connected (also one plugged in later); a colour picked stays fixed; off leaves it as the pad has it. LARP_DS_LIGHTBAR also takes any #RRGGBB.",
        target: Target::Pad(PadPart::Lightbar),
        choices: &[c("magenta", 0.0), c("red", 1.0), c("amber", 2.0), c("white", 3.0), c("off", 4.0)],
        when: When::Restart("read once, when the pads are first opened"),
        env: Some("LARP_DS_LIGHTBAR"),
    },
    Setting {
        key: "ds_menu_quiet",
        page: Page::Picture,
        label: "Quiet in menus",
        about: "No trigger effect, motor rumble or haptics on a PlayStation pad while the game shows its pause menu, map, a loading screen, a shop or the weapon wheel, as on the PS5. Off keeps them. Example: on, a weapon drawn under the weapon wheel does not rumble.",
        target: Target::DualSense(DsKnob::MenuQuiet),
        choices: &[c("on", 1.0), c("off", 0.0)],
        when: When::Now,
        env: Some("LARP_DS_MENU_QUIET"),
    },
    Setting {
        key: "ds_strength",
        page: Page::Picture,
        label: "Strength",
        about: "The PS5's Vibration & Haptics Strength slider: rumble and haptics together, 10 full, 0 none (the triggers keep their own strength). Example: 5 halves both.",
        target: Target::DualSense(DsKnob::Strength),
        choices: &[
            c("10", 10.0), c("9", 9.0), c("8", 8.0), c("7", 7.0), c("6", 6.0), c("5", 5.0),
            c("4", 4.0), c("3", 3.0), c("2", 2.0), c("1", 1.0), c("0", 0.0),
        ],
        when: When::Now,
        env: Some("LARP_DS_HAPTICS_STRENGTH"),
    },
    Setting {
        key: "ds_comfort",
        page: Page::Picture,
        label: "Comfort",
        about: "The share of all vibration the hand feels: the motors, the haptics and, half as much, the triggers' buzz. Lower it when long drives tire the hand. Example: 35% (StrangerIX's own).",
        target: Target::DualSense(DsKnob::Comfort),
        choices: &[
            c("100%", 100.0), c("90%", 90.0), c("80%", 80.0), c("70%", 70.0), c("60%", 60.0),
            c("50%", 50.0), c("35%", 35.0), c("25%", 25.0), c("10%", 10.0),
        ],
        when: When::Now,
        env: Some("LARP_DS_COMFORT"),
    },
    Setting {
        key: "ds_haptics_volume",
        page: Page::Picture,
        label: "Haptics volume",
        about: "How loud the haptic actuators play the game's haptic sounds (with Haptics on, over USB). Example: +2 dB for softer haptics, +14 dB for the strongest.",
        target: Target::DualSense(DsKnob::HapticsVolume),
        choices: &[
            c("+14 dB", 14.0), c("+12 dB", 12.0), c("+10 dB", 10.0), c("+8 dB", 8.0), c("+6 dB", 6.0),
            c("+4 dB", 4.0), c("+2 dB", 2.0), c("0 dB", 0.0), c("-4 dB", -4.0), c("-8 dB", -8.0), c("-12 dB", -12.0),
        ],
        when: When::Now,
        env: Some("LARP_HAPTICS_GAIN_DB"),
    },
    Setting {
        key: "ds_haptics_boost",
        page: Page::Picture,
        label: "Haptics boost",
        about: "Lifts the quiet, steady haptics (an engine, the road, a hull on water) that are hardly felt; loud hits are never raised. More in a vehicle. Example: 100%, an engine at -36 dB comes 7 dB up in a car.",
        target: Target::DualSense(DsKnob::HapticsBoost),
        choices: &[c("off", 0.0), c("25%", 25.0), c("50%", 50.0), c("75%", 75.0), c("100%", 100.0), c("150%", 150.0), c("200%", 200.0)],
        when: When::Now,
        env: Some("LARP_DS_HAPTICS_LIFT"),
    },
    Setting {
        key: "ds_haptics_softening",
        page: Page::Picture,
        label: "Haptics softening",
        about: "Holds the loud haptic hits down (3 to 1 above -14 dB) and cuts the thumps under 30 Hz, so shots, crashes and landings come 6-9 dB softer and the texture stays. Example: on for long sessions.",
        target: Target::DualSense(DsKnob::HapticsSoftening),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_HAPTICS_TAME"),
    },
    Setting {
        key: "ds_turbulence",
        page: Page::Picture,
        label: "Plane turbulence",
        about: "In a plane, a swelling low air rumble on the haptics while the left stick is held off centre (a bank, a climb, a dive), stronger the further it is held. Example: 60%.",
        target: Target::DualSense(DsKnob::Turbulence),
        choices: &[c("off", 0.0), c("25%", 25.0), c("60%", 60.0), c("100%", 100.0), c("150%", 150.0), c("200%", 200.0)],
        when: When::Now,
        env: Some("LARP_DS_TURBULENCE"),
    },
    Setting {
        key: "ds_motor_rumble",
        page: Page::Picture,
        label: "Motor rumble",
        about: "The two motors' share of the game's rumble on a PlayStation pad (Rumble off still stops every pad). With Haptics on, lower it to feel mostly the haptics; Bluetooth pads have only the motors. Example: 50%.",
        target: Target::DualSense(DsKnob::MotorRumble),
        choices: &[c("100%", 100.0), c("75%", 75.0), c("50%", 50.0), c("25%", 25.0), c("0%", 0.0)],
        when: When::Now,
        env: Some("LARP_DS_RUMBLE_SCALE"),
    },
    Setting {
        key: "ds_rumble_boost",
        page: Page::Picture,
        label: "Rumble boost",
        about: "Raises the two motors' rumble over the game's, each motor at most its full speed: the strongest rumble stays, the weaker comes up. Example: 150% for a light pad.",
        target: Target::DualSense(DsKnob::RumbleBoost),
        choices: &[c("100%", 100.0), c("150%", 150.0), c("200%", 200.0), c("300%", 300.0)],
        when: When::Now,
        env: Some("LARP_DS_RUMBLE_BOOST"),
    },
    Setting {
        key: "ds_trigger_resistance",
        page: Page::Picture,
        label: "Trigger resistance",
        about: "The PS5 version's Adaptive Triggers Resistance: the triggers push back (weapons, the brake, the throttle). Off leaves them free and keeps the buzz. Example: off for a plain trigger pull.",
        target: Target::DualSense(DsKnob::TriggerResistance),
        choices: &[c("on", 1.0), c("off", 0.0)],
        when: When::Now,
        env: Some("LARP_DS_TRIGGER_RESISTANCE"),
    },
    Setting {
        key: "ds_trigger_buzz",
        page: Page::Picture,
        label: "Trigger buzz",
        about: "The PS5 version's Adaptive Triggers Vibration: the triggers buzz (automatic fire, the engine, the trigger rumble). Off keeps the resistance. Example: off if the buzz is too much.",
        target: Target::DualSense(DsKnob::TriggerBuzz),
        choices: &[c("on", 1.0), c("off", 0.0)],
        when: When::Now,
        env: Some("LARP_DS_TRIGGER_VIBRATION"),
    },
    Setting {
        key: "ds_triggers_cars",
        page: Page::Picture,
        label: "Triggers: cars",
        about: "Steps added to the game's own trigger points in a car (L2's brake point, R2's speed-limit notch); the rest of the pull stays free. Example: +5 (StrangerIX's own) makes the brake point and the notch firm.",
        target: Target::DualSense(DsKnob::ClassForce(0)),
        choices: VEHICLE_STEPS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "ds_triggers_motorbikes",
        page: Page::Picture,
        label: "Triggers: motorbikes",
        about: "Steps added to the game's own trigger points on a motorbike; the rest of the pull stays free. Example: +3.",
        target: Target::DualSense(DsKnob::ClassForce(7)),
        choices: VEHICLE_STEPS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "ds_triggers_boats",
        page: Page::Picture,
        label: "Triggers: boats",
        about: "Steps added to the game's own trigger points in a boat (an airboat too); the rest of the pull stays free. Example: +3.",
        target: Target::DualSense(DsKnob::ClassForce(9)),
        choices: VEHICLE_STEPS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "ds_triggers_planes",
        page: Page::Picture,
        label: "Triggers: planes",
        about: "Steps added to the game's own trigger points in a plane; the rest of the pull stays free. Example: +2.",
        target: Target::DualSense(DsKnob::ClassForce(1)),
        choices: VEHICLE_STEPS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "ds_triggers_bicycles",
        page: Page::Picture,
        label: "Triggers: bicycles",
        about: "Steps added to the game's own trigger points on a bicycle; the rest of the pull stays free. Example: +2 (StrangerIX's own).",
        target: Target::DualSense(DsKnob::ClassForce(5)),
        choices: VEHICLE_STEPS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "ds_triggers_on_foot",
        page: Page::Picture,
        label: "Triggers: on foot",
        about: "On foot (weapons, the gym, tools; the game does not tell them apart) the trigger force in proportion to the game's: -3 a quarter, +4 double, up to the pad's most. Example: +2, a pistol's 2 becomes 3.",
        target: Target::DualSense(DsKnob::FootForce),
        choices: &[c("+0", 0.0), c("+1", 1.0), c("+2", 2.0), c("+3", 3.0), c("+4", 4.0), c("-1", -1.0), c("-2", -2.0), c("-3", -3.0)],
        when: When::Now,
        env: Some("LARP_DS_FOOT_FORCE"),
    },
    Setting {
        key: "ds_speed_limiter",
        page: Page::Picture,
        label: "Speed limit notch",
        about: "The PS5 version's Adaptive Speed Limiter: in a car R2 has a notch where the game asks for one (at 70% of the pull, past it full throttle). Example: off for a smooth R2.",
        target: Target::DualSense(DsKnob::SpeedLimiter),
        choices: &[c("on", 1.0), c("off", 0.0)],
        when: When::Now,
        env: Some("LARP_DS_SPEED_LIMITER"),
    },
    Setting {
        key: "ds_brake_click",
        page: Page::Picture,
        label: "Brake click (L2)",
        about: "In a vehicle, a click at 30-50% of L2 when the game sends no brake shape: brake up to it for a clean stop, past it to lock the wheels. Example: on with Triggers: cars +2.",
        target: Target::DualSense(DsKnob::BrakeClick),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_BRAKE_POINT"),
    },
    Setting {
        key: "ds_debug_log",
        page: Page::Picture,
        label: "Debug log",
        about: "Writes the DualSense's effects, rumble, haptics levels, place and trigger pull to the log; F8 drops a numbered mark. For a report on GitHub. Example: on, then F8 each time you switch weapon or vehicle.",
        target: Target::DualSense(DsKnob::DebugLog),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_DIAG"),
    },
    Setting {
        key: "ds_debug_pictures",
        page: Page::Picture,
        label: "Debug pictures",
        about: "With the debug log on: small time-stamped screenshots in data\\ds-shots on place changes, weapon draws, F8 and every 12 s, named in the log. Stays on this PC. Example: on for one short drive, then off.",
        target: Target::DualSense(DsKnob::DebugPictures),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "pad_hides_cursor",
        page: Page::Picture,
        label: "Hide cursor on controller",
        about: "On by default: while a pad plays and the game's window has the focus, the mouse cursor hides; moving the mouse, a mouse button or a key shows it again (CNF's larp, by way of larp-frontier).",
        target: Target::Pad(PadPart::HidesCursor),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Restart("read once, when the pads are first opened"),
        env: Some("LARP_PAD_HIDES_CURSOR"),
    },
    Setting {
        key: "pad_first_person_hold",
        page: Page::Picture,
        label: "Hold View for first person",
        about: "Off by default. On: hold the controller's camera button (View on Xbox, Create or the touchpad press on PlayStation) half a second to switch first person on and off, as F7 does: the controller's way into first person. Its taps still cycle the third-person views, given to the game when the button comes up. In menus, the map and pause the button is the game's as ever. The keyboard is not affected.",
        target: Target::Pad(PadPart::FirstPersonHold),
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_PAD_FIRST_PERSON_HOLD"),
    },
    Setting {
        key: "perf_position",
        page: Page::Picture,
        label: "Position",
        about: "Where the performance panel (F1 or F9) sits on the picture. It moves at once.",
        target: Target::Perf(Perf::Position),
        choices: &[
            c("top left", 0.0),
            c("top centre", 1.0),
            c("top right", 2.0),
            c("bottom left", 3.0),
            c("bottom centre", 4.0),
            c("bottom right", 5.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "perf_size",
        page: Page::Picture,
        label: "Size",
        about: "The performance panel's size: its text is drawn at that size, sharp at every one.",
        target: Target::Perf(Perf::Size),
        choices: &[c("75%", 75.0), c("100%", 100.0), c("125%", 125.0), c("150%", 150.0), c("175%", 175.0), c("200%", 200.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "perf_layout",
        page: Page::Picture,
        label: "Layout",
        about: "Full: frame rate, the frames' graph, lows, the card, the processor (the game's share and the system's), memory and pipelines. Compact: the frame rate, the game's processor share and the frame time.",
        target: Target::Perf(Perf::Layout),
        choices: &[c("full", 0.0), c("compact", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "perf_background",
        page: Page::Picture,
        label: "Background",
        about: "See-through lets the game show behind the performance panel; solid hides it.",
        target: Target::Perf(Perf::Background),
        choices: &[c("see-through", 0.0), c("solid", 1.0)],
        when: When::Now,
        env: None,
    },
    // The launcher's Theme and Accent colour rows write these (1.4); LARP_THEME and LARP_ACCENT give them at
    // the start (larp_hle settings `THEME_VARIABLES`) without fixing them: these rows still change them.
    Setting {
        key: "ui_theme",
        page: Page::Picture,
        label: "Menu theme",
        about: "The colours of larp's in-game panels: this menu, the performance panel and the shaders' progress. Dark (the default), light (a light grey, more opaque over bright scenes), high contrast (black, white and yellow) or OLED black. The launcher's Theme row sets the same. It changes at once.",
        target: Target::Perf(Perf::Theme),
        choices: &[c("dark", 0.0), c("light", 1.0), c("contrast", 2.0), c("oled", 3.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "ui_accent",
        page: Page::Picture,
        label: "Menu accent",
        about: "The accent colour of larp's in-game panels: the selected row, the arrows, the line on top. Orange is the default. High contrast always uses yellow. The launcher's Accent colour row sets the same. It changes at once.",
        target: Target::Perf(Perf::Accent),
        choices: &[c("orange", 0.0), c("blue", 1.0), c("green", 2.0), c("purple", 3.0), c("red", 4.0), c("pink", 5.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "scaling_mode",
        page: Page::Picture,
        label: "Render scale (upscaler off)",
        about: "Upscaler off: the game's own anti-aliasing (TAA) at this render scale, each side as a part of the output's; 1/1 is native (the output's size, the game's TAA with no upscaling). Default 2/3, the game's own. While DLSS or FSR upscales, Upscaler mode sets the render size instead. Frame generation and Upscaler sharpening work with it too.",
        // The title's temporal pass's scene scale (`apps/larp` `temporal_scale`), no longer
        // advancedGraphics.scalingMode (0x594), which the render size does not follow on this
        // path; the texts are as before.
        target: Target::OwnScale,
        choices: &[
            c("1/2", 0.5),
            c("2/3", 2.0 / 3.0),
            c("3/4", 0.75),
            c("4/5", 0.8),
            c("5/6", 5.0 / 6.0),
            c("7/8", 0.875),
            c("9/10", 0.9),
            c("11/12", 11.0 / 12.0),
            c("14/15", 14.0 / 15.0),
            c("29/30", 29.0 / 30.0),
            c("1/1", 1.0),
        ],
        when: When::Reset,
        env: Some("LARP_TAA_SCALE"),
    },
    Setting {
        key: "taa",
        page: Page::Picture,
        label: "Temporal anti-aliasing",
        about: "The title's temporal anti-aliasing: 0 turns it off, above 0 on (1 is the title's default).",
        // graphics.taa: frame_settings_apply_sharpen_taa_fsr (> 0, == 1).
        target: field(0x4CC, Kind::I32),
        choices: &[c("0", 0.0), c("1", 1.0), c("2", 2.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur",
        page: Page::Picture,
        label: "Motion blur",
        about: "The title's motion blur.",
        // advancedGraphics.motionBlur: frame_settings_apply_motion_blur.
        target: field(0x56C, Kind::Bool),
        choices: SWITCH,
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur_limit",
        page: Page::Picture,
        label: "Motion blur limit",
        about: "Longest blur, the limit of the motion blur's length (the title's default is 16).",
        // advancedGraphics.motionBlurLimit: read every frame by
        // frame_settings_apply_motion_blur.
        target: field(0x570, Kind::F32),
        choices: &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "motion_blur_scale",
        page: Page::Picture,
        label: "Motion blur scale",
        about: "Strength of the motion blur, a factor on its length (the title's default is 1).",
        target: field(0x574, Kind::F32),
        choices: &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "gamma",
        page: Page::Picture,
        label: "Gamma",
        about: "The picture's gamma, 2.4 at the title's default of 15 (gamma x 0.0533 + 1.6).",
        // graphics.gamma: frame_render_settings_init_q at the renderer's
        // start, and frame_settings_listener_gamma_q, a listener of the
        // settings manager's, at every apply that changes it.
        target: field(0x490, Kind::U32),
        choices: &[
            c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0),
            c("8", 8.0), c("9", 9.0), c("10", 10.0), c("11", 11.0), c("12", 12.0), c("13", 13.0), c("14", 14.0),
            c("15", 15.0), c("16", 16.0), c("17", 17.0), c("18", 18.0), c("19", 19.0), c("20", 20.0), c("21", 21.0),
            c("22", 22.0), c("23", 23.0), c("24", 24.0), c("25", 25.0), c("26", 26.0), c("27", 27.0), c("28", 28.0),
            c("29", 29.0), c("30", 30.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "sync_interval",
        page: Page::Picture,
        label: "Sync interval",
        about: "Display refreshes a frame; it sets the frame rate only while the frame-rate cap is 0. Default: 1 where the screen has variable refresh (G-SYNC/FreeSync; LARP_NO_TEARING=1 keeps the title's), else the title's 2 (half the refresh).",
        // video.vSync: frame_settings_target_fps.
        target: field(0x664, Kind::U32),
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)],
        when: When::Reset,
        env: None,
    },
    untested("desired_fps", "Desired frame rate", "A frame rate the title keeps beside the cap; no reader of it was found.", 0x49c, Kind::U32, &[c("30", 30.0), c("40", 40.0), c("60", 60.0)], When::Now),
    untested("directional_shadow_quality", "Sun shadow quality", "Quality of the sun's shadows.", 0x4a0, Kind::I32, QUALITY, When::Reset),
    console_field("global_illumination_quality", "Global illumination quality", "Quality of the global illumination. Default: the console's own (Series S and X: medium). Known issue PR #248 at Ultra: an 8 x 8 grid on cars and glass at 1440p and up. Picking a value the consoles don't use asks first.", 0x4a8, Kind::I32, QUALITY, When::Reset),
    untested("graphics_quality_preset", "Graphics quality preset", "The title's graphics preset number; no reader of it was found.", 0x4ac, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("lighting_quality", "Lighting quality", "Quality of the lighting.", 0x4b4, Kind::I32, QUALITY, When::Now),
    untested("local_shadow_quality", "Local shadow quality", "Quality of the shadows of local lights.", 0x4b8, Kind::I32, QUALITY, When::Reset),
    untested("mirror_quality", "Mirror quality", "Quality of mirror reflections.", 0x4bc, Kind::I32, QUALITY, When::Reset),
    untested("particle_quality", "Particle quality", "Quality of particles.", 0x4c0, Kind::I32, QUALITY, When::Now),
    untested("reflection_quality", "Reflection quality", "Quality of reflections.", 0x4c4, Kind::I32, QUALITY, When::Reset),
    untested("subsurface_scatter_quality", "Subsurface scattering", "Quality of subsurface scattering (skin and the like).", 0x4c8, Kind::I32, QUALITY, When::Reset),
    untested("tessellation", "Tessellation", "Tessellation level.", 0x4d0, Kind::I32, QUALITY, When::Now),
    untested("texture_quality", "Texture quality", "Texture quality; no reader of it was found.", 0x4d4, Kind::I32, QUALITY, When::Now),
    untested("volumetrics_quality", "Volumetrics quality", "Quality of volumetric effects (fog, light shafts).", 0x4d8, Kind::I32, QUALITY, When::Now),
    untested("water_quality", "Water quality", "Quality of water.", 0x4dc, Kind::I32, QUALITY, When::Now),
    untested("async_compute_enabled", "Asynchronous compute", "Lets the title run work on its asynchronous compute queue.", 0x4f0, Kind::Bool, SWITCH, When::Now),
    untested("alpha_transmission", "Light through thin surfaces", "Quality of light through thin surfaces (leaves, cloth).", 0x4f4, Kind::I32, QUALITY, When::Now),
    console_field("bvh_quality", "Ray-tracing structure quality", "Quality of the structures the rays are traced through. Default: the console's own (Series S: low, Series X: high). ultra+ is the title's tier 4, not yet tested here (PR #248). Picking a value the consoles don't use asks first.", 0x4f8, Kind::I32, QUALITY_BVH, When::Now),
    untested("damage_models_enabled", "Damage models", "Damage models of vehicles and objects.", 0x4fc, Kind::Bool, SWITCH, When::Now),
    untested("decal_quality", "Decal quality", "Quality of decals.", 0x500, Kind::I32, QUALITY, When::Now),
    untested("decoration_resolution_shift", "Decoration texture shift", "Resolution of decoration textures, as a power-of-two shift down.", 0x504, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Reset),
    untested("deepsurface_quality", "Deep surface quality", "Quality of deep surfaces (snow, mud, sand that deforms).", 0x508, Kind::I32, QUALITY, When::Reset),
    untested("directional_screen_space_shadow_quality", "Sun screen-space shadows", "Quality of the sun's screen-space shadows.", 0x50c, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("fur_display_quality", "Fur display quality", "Quality of fur.", 0x514, Kind::I32, QUALITY, When::Now),
    untested("grass_lod", "Grass detail distance", "Distance scale of grass detail.", 0x518, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("hair_gpu_memory_budget", "Hair memory budget", "Memory budget of hair on the card.", 0x51c, Kind::I32, QUALITY, When::Now),
    untested("hair_simulation_quality", "Hair simulation quality", "Quality of the hair simulation.", 0x520, Kind::I32, QUALITY, When::Now),
    untested("lod_scale", "Object detail distance", "Distance scale of object detail.", 0x524, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_global", "Texture distance, all", "Texture detail distance scale, all textures.", 0x528, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_mat_high", "Texture distance, high mat.", "Texture detail distance scale, high-detail materials.", 0x52c, Kind::F32, &[c("0.0625", 0.0625), c("0.125", 0.125), c("0.1875", 0.1875), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("tex_lod_scale_mat_med", "Texture distance, medium mat.", "Texture detail distance scale, medium-detail materials.", 0x530, Kind::F32, &[c("0.125", 0.125), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("2", 2.0)], When::Now),
    untested("tex_lod_scale_mat_low", "Texture distance, low mat.", "Texture detail distance scale, low-detail materials.", 0x534, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_buildings", "Texture distance, buildings", "Texture detail distance scale, buildings.", 0x538, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_objects", "Texture distance, objects", "Texture detail distance scale, objects.", 0x53c, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_hd", "Texture distance, HD models", "Texture detail distance scale, high-detail models.", 0x540, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_orphan_hd", "Texture distance, lone HD", "Texture detail distance scale, high-detail models without a parent.", 0x544, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_lod", "Texture distance, distant", "Texture detail distance scale, distant models.", 0x548, Kind::F32, &[c("0.5", 0.5), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("tex_lod_scale_slod1", "Texture distance, far 1", "Texture detail distance scale, far models, level 1.", 0x54c, Kind::F32, &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("16", 16.0)], When::Now),
    untested("tex_lod_scale_slod2", "Texture distance, far 2", "Texture detail distance scale, far models, level 2.", 0x550, Kind::F32, &[c("2", 2.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("32", 32.0)], When::Now),
    untested("tex_lod_scale_slod3", "Texture distance, far 3", "Texture detail distance scale, far models, level 3.", 0x554, Kind::F32, &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("64", 64.0)], When::Now),
    untested("tex_lod_scale_slod4", "Texture distance, far 4", "Texture detail distance scale, far models, level 4.", 0x558, Kind::F32, &[c("8", 8.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("48", 48.0), c("64", 64.0), c("128", 128.0)], When::Now),
    untested("small_cull_threshold", "Small object cull size", "Size under which small objects are not drawn.", 0x55c, Kind::F32, &[c("0", 0.0), c("0.5", 0.5), c("1", 1.0), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("max_tex_upgrades_per_frame", "Texture upgrades a frame", "Texture detail upgrades the streamer makes a frame at most.", 0x560, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("5", 5.0), c("10", 10.0), c("20", 20.0), c("40", 40.0)], When::Now),
    untested("texture_streaming_quality", "Texture streaming quality", "Quality of texture streaming.", 0x564, Kind::I32, QUALITY, When::Now),
    untested("lens_flares_screen_res_div_exponent", "Lens flare resolution shift", "Resolution of lens flares, as a power-of-two division of the screen.", 0x568, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)], When::Now),
    untested("ped_max_texture_quality", "People texture limit", "Highest texture quality of people.", 0x57c, Kind::I32, QUALITY, When::Now),
    untested("ped_prop_max_texture_quality", "People props texture limit", "Highest texture quality of people's props.", 0x580, Kind::I32, QUALITY, When::Now),
    untested("pom_quality", "Parallax occlusion quality", "Quality of parallax occlusion mapping.", 0x584, Kind::I32, QUALITY, When::Now),
    console_field("rt_directional_shadows", "Ray-traced sun shadows", "Ray-traced shadows of the sun: held at default, the console's own (Series S and X: low), as in 1.3 RC4; there hair casts its shadow in the sun. Higher values cost about 12% fps and are refused (Developer mode allows them). Known issue above Low: hair casts no shadow in the sun (the ray-traced levels leave hair out).", 0x588, Kind::I32, QUALITY_LOW_ONLY, When::Now),
    console_field("rt_local_shadows", "Ray-traced local shadows", "Ray-traced shadows of local lights (lamps): held at default, the console's own (Series S and X: low; backlit hair is brighter there, without its own shadow), as in 1.3 RC4. Higher values cost about 12% fps and are refused (Developer mode allows them). Known issue #244 above Low: black 16 x 16 blocks in lamp shadows.", 0x58c, Kind::I32, QUALITY_LOW_ONLY, When::Now),
    console_field("rt_lod_light_shadows", "Ray-traced distant lights", "Ray-traced shadows of distant lights. Default: the console's own (Series S and X: off). Picking a value the consoles don't use asks first.", 0x590, Kind::Bool, SWITCH, When::Now),
    console_field("rt_dynamic_shadows", "Ray-traced moving shadows", "Ray-traced shadows of moving objects. Default: the console's own (Series S and X: on). Picking a value the consoles don't use asks first.", 0x591, Kind::Bool, SWITCH, When::Now),
    untested("shadow_alpha_shadow_quality", "See-through shadow quality", "Quality of shadows of see-through surfaces.", 0x59c, Kind::I32, QUALITY, When::Now),
    untested("shadow_alpha_tinted_shadows", "Tinted see-through shadows", "Tinted shadows of see-through surfaces.", 0x5a0, Kind::Bool, SWITCH, When::Now),
    untested("shadow_grass_shadows", "Grass shadows", "Quality of grass shadows.", 0x5a4, Kind::I32, QUALITY, When::Now),
    untested("shadow_long_shadows", "Long shadows", "Long shadows.", 0x5a8, Kind::Bool, SWITCH, When::Now),
    untested("shadow_particle_shadows", "Particle shadows", "Shadows of particles.", 0x5a9, Kind::Bool, SWITCH, When::Now),
    console_field("shadow_soft_shadows", "Soft shadows", "Soft shadows. larp's default: Low, as dilih-stable is tested. The console's own (Series S and X: high). Picking a value the consoles don't use asks first.", 0x5ac, Kind::I32, QUALITY, When::Reset),
    untested("sharpen_intensity", "Sharpening strength (adv.)", "A second sharpening strength, of the advanced part; no reader of it was found.", 0x5b4, Kind::F32, &[c("0", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5), c("2", 2.0)], When::Now),
    untested("ssro_sample_count", "Screen-space samples", "Samples of the screen-space reflection and occlusion.", 0x5b8, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("transfer_queues_enabled", "Transfer queues", "Lets the title use its transfer queues.", 0x5c4, Kind::Bool, SWITCH, When::Now),
    untested("tree_quality", "Tree quality", "Quality of trees.", 0x5c8, Kind::I32, QUALITY, When::Now),
    untested("tree_tessellation_enabled", "Tree tessellation", "Tessellation of trees.", 0x5cc, Kind::Bool, SWITCH, When::Now),
    untested("imposter_quality", "Imposter quality", "Quality of imposters (flat stand-ins for distant objects).", 0x5d0, Kind::I32, QUALITY, When::Now),
    untested("vehicle_lod_bias", "Vehicle detail bias", "Detail bias of vehicles.", 0x5d4, Kind::F32, &[c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("vehicle_max_texture_quality", "Vehicle texture limit", "Highest texture quality of vehicles.", 0x5d8, Kind::I32, QUALITY, When::Now),
    untested("vehicle_hd_count", "High-detail vehicles", "Vehicles in high detail at once.", 0x5dc, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0)], When::Now),
    untested("volumetrics_lighting_quality", "Volumetric lighting quality", "Quality of the lighting of volumetric effects.", 0x5e0, Kind::I32, QUALITY, When::Reset),
    untested("volumetrics_raymarch_resolution_unclamped", "Volumetric full resolution", "Ray marching of volumetric effects at an unclamped resolution.", 0x5e8, Kind::Bool, SWITCH, When::Reset),
    untested("water_lighting_quality", "Water lighting quality", "Quality of the lighting of water.", 0x5ec, Kind::I32, QUALITY, When::Reset),
    untested("water_reflection_res_x", "Water reflection width", "Width of the water reflection.", 0x5f0, Kind::I32, &[c("256", 256.0), c("512", 512.0), c("1024", 1024.0), c("2048", 2048.0)], When::Now),
    untested("water_reflection_res_y", "Water reflection height", "Height of the water reflection.", 0x5f4, Kind::I32, &[c("128", 128.0), c("256", 256.0), c("512", 512.0), c("1024", 1024.0)], When::Now),
    untested("water_reflection_ssr", "Water screen-space reflection", "Screen-space reflections on water.", 0x5f8, Kind::Bool, SWITCH, When::Now),
    untested("water_simulation_quality", "Water simulation quality", "Quality of the water simulation.", 0x604, Kind::I32, QUALITY, When::Reset),
    untested("water_surface_wave_sim_quality", "Water wave simulation", "Quality of the water surface wave simulation.", 0x608, Kind::I32, QUALITY, When::Now),
    untested("water_tessellation_quality", "Water tessellation", "Tessellation of water.", 0x60c, Kind::I32, QUALITY, When::Now),
    untested("weapon_max_texture_quality", "Weapon texture limit", "Highest texture quality of weapons.", 0x610, Kind::I32, QUALITY, When::Now),
    untested("world_height_shadow_quality", "Height-map shadow quality", "Quality of the world height-map shadows.", 0x614, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("map_msaa", "Map multisampling", "Multisampling of the map.", 0x618, Kind::Bool, SWITCH, When::Now),
    untested("vrs_enabled", "Variable-rate shading", "Variable-rate shading.", 0x619, Kind::Bool, SWITCH, When::Now),
    untested("timecycle_quality", "Time-of-day quality", "Quality of the time-of-day effects.", 0x61c, Kind::I32, QUALITY, When::Now),
    untested("manual_mip_bias", "Texture level bias", "Texture level bias added by hand (below 0 sharper, above 0 blurrier).", 0x620, Kind::F32, &[c("-2", -2.0), c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_every_menu_option_is_on_a_topic_page() {
        let mut keys: Vec<&str> = SETTINGS.iter().map(|s| s.key).collect();
        keys.sort_unstable();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n, "a key twice");
        for s in SETTINGS.iter().filter(|s| !s.at_launch()) {
            assert!(TOPICS.contains(&s.topic()), "{}", s.key);
        }
        // Every topic page has options.
        for t in TOPICS {
            assert!(SETTINGS.iter().any(|s| !s.at_launch() && s.topic() == t), "{} is empty", t.name());
        }
    }

    #[test]
    fn the_experimental_options_are_the_untested_group_and_the_rows_labelled_untested() {
        for s in SETTINGS {
            let marked = s.label.contains("(untested)");
            assert_eq!(s.experimental(), s.page == Page::Untested || marked, "{}", s.key);
            assert_eq!(UNVERIFIED.contains(&s.key), marked, "{}: UNVERIFIED and the label's mark agree", s.key);
        }
        for key in UNVERIFIED {
            assert!(SETTINGS.iter().any(|s| s.key == *key), "{key} is an option");
        }
        let of = |key: &str| SETTINGS.iter().find(|s| s.key == key).unwrap().experimental();
        assert!(of("water_quality") && of("gi_high_plus"));
        assert!(!of("upscaler") && !of("frame_rate") && !of("ds_bt_haptics"));
        // RT denoiser clarity is a player's row since 1.4 (off by default since 1.4.1, crisp a choice; owner).
        assert!(!of("rt_clarity"));
        let clarity = SETTINGS.iter().find(|s| s.key == "rt_clarity").unwrap();
        assert_eq!(clarity.label, "RT denoiser clarity");
        assert_eq!(clarity.target.layer_default(), Some("off"));
        assert_eq!(
            clarity.choices.iter().map(|c| (c.text, c.value)).collect::<Vec<_>>(),
            [("off", 0.0), ("crisp", 1.0), ("gi", 3.0), ("max", 4.0), ("raw", 2.0), ("auto", 5.0)]
        );
        // The settings with console defaults are a player's to change: not experimental.
        for d in CONSOLE_DEFAULTS {
            assert!(!of(d.key), "{}", d.key);
        }
    }

    #[test]
    fn upscaler_auto_exposure_is_an_upscaling_switch_off_by_default_taken_at_the_next_start() {
        // RC4.1 (owner 2026-12-10): the 1.3 default (off) made a setting; the variable still wins.
        let s = SETTINGS.iter().find(|s| s.key == "upscaler_auto_exposure").unwrap();
        assert_eq!(s.label, "Upscaler auto exposure");
        assert!(s.about.starts_with("The upscaler (DLSS, Ray Reconstruction, FSR) measures the picture's brightness itself"));
        assert!(s.about.contains("Off (default): the game's exposure, no brightness pumping at night. On: the old way."));
        assert_eq!(s.target, Target::UpscalerAutoExposure);
        assert_eq!(s.choices.iter().map(|c| (c.text, c.value)).collect::<Vec<_>>(), [("off", 0.0), ("on", 1.0)]);
        assert!(matches!(s.when, When::Restart(_)), "read once, at the upscaler's first frame");
        assert_eq!(s.env, Some("LARP_UPSCALER_AUTO_EXPOSURE"));
        assert_eq!(s.target.layer_default(), Some("off: the game's exposure"));
        assert_eq!(s.topic(), Topic::Upscaling);
        assert!(!s.experimental() && !s.at_launch() && !s.target.in_block());
    }

    #[test]
    fn options_land_on_the_pages_of_their_topic() {
        let topic = |key: &str| SETTINGS.iter().find(|s| s.key == key).unwrap().topic();
        assert_eq!(topic("frame_rate"), Topic::Display);
        assert_eq!(topic("upscaler"), Topic::Upscaling);
        assert_eq!(topic("texture_detail"), Topic::Upscaling);
        assert_eq!(topic("upscaler_auto_exposure"), Topic::Upscaling);
        assert_eq!(topic("rt_directional_shadows"), Topic::RayTracing);
        assert_eq!(topic("shadow_soft_shadows"), Topic::RayTracing);
        assert_eq!(topic("bvh_quality"), Topic::RayTracing);
        assert_eq!(topic("water_quality"), Topic::Detail);
        assert_eq!(topic("reflex"), Topic::FrameGeneration);
        assert_eq!(topic("ds_triggers"), Topic::DualSense);
        for key in ["ds_lightbar", "ds_menu_quiet", "ds_triggers_cars", "ds_debug_pictures"] {
            assert_eq!(topic(key), Topic::DualSense);
        }
        assert_eq!(topic("button_prompts"), Topic::Controller);
        assert_eq!(topic("first_person_fov"), Topic::Display);
        assert_eq!(topic("exit_game"), Topic::Display);
        assert_eq!(topic("pad_hides_cursor"), Topic::Controller);
        assert_eq!(topic("pad_first_person_hold"), Topic::Controller);
        assert_eq!(topic("pad_rumble"), Topic::Controller);
        assert_eq!(topic("ds_trigger_strength"), Topic::DualSense);
        assert_eq!(topic("ds_haptics"), Topic::DualSense);
        assert_eq!(topic("monitor"), Topic::Display);
        assert_eq!(topic("frame_cap"), Topic::Display);
        assert_eq!(topic("frame_pacing"), Topic::Display);
        assert_eq!(topic("hdr_tonemap"), Topic::Display);
        assert_eq!(topic("dlss_mfg_unlock"), Topic::FrameGeneration);
        for key in ["season", "weather", "weather_hold", "time_of_day", "day_length", "field_of_view", "hide_cursor", "crowd_density", "traffic_density"] {
            assert_eq!(topic(key), Topic::World);
        }
        for key in ["perf_position", "perf_size", "perf_layout", "perf_background", "ui_theme", "ui_accent"] {
            assert_eq!(topic(key), Topic::PerfOverlay);
        }
    }

    #[test]
    fn the_console_default_settings_offer_the_titles_whole_list_but_two_held_at_low_in_a_players_run() {
        let row = |key: &str| SETTINGS.iter().find(|s| s.key == key).unwrap();
        let texts = |key: &str| row(key).all_choices().iter().map(|c| c.text).collect::<Vec<_>>();
        let players = |key: &str| row(key).choices.iter().map(|c| c.text).collect::<Vec<_>>();
        let keys: Vec<&str> = CONSOLE_DEFAULTS.iter().map(|d| d.key).collect();
        assert_eq!(
            keys,
            [
                "global_illumination_quality",
                "bvh_quality",
                "rt_directional_shadows",
                "rt_local_shadows",
                "rt_lod_light_shadows",
                "rt_dynamic_shadows",
                "shadow_soft_shadows"
            ]
        );
        for key in ["global_illumination_quality", "rt_directional_shadows", "rt_local_shadows", "shadow_soft_shadows"] {
            assert_eq!(texts(key), ["low", "medium", "high", "ultra"], "{key}");
        }
        assert_eq!(texts("bvh_quality"), ["low", "medium", "high", "ultra", "ultra+"]);
        assert_eq!(texts("rt_lod_light_shadows"), ["off", "on"]);
        assert_eq!(texts("rt_dynamic_shadows"), ["off", "on"]);
        // 1.3.1, as in 1.3 RC4: a player's run has Low alone for the sun and lamp shadows (the structures too
        // until 1.4: owner 12-12, "use high bvh default").
        let held: Vec<&str> = HELD_BACK.iter().map(|(k, _)| *k).collect();
        assert_eq!(held, ["rt_directional_shadows", "rt_local_shadows"]);
        for key in held {
            assert_eq!(players(key), ["low"], "{key}");
        }
        for key in ["global_illumination_quality", "bvh_quality", "shadow_soft_shadows", "rt_lod_light_shadows", "rt_dynamic_shadows"] {
            assert_eq!(players(key), texts(key), "{key}");
        }
        // Each a player's row of F10 and the file's [picture], with both consoles' defaults and each known
        // issue's first value among its values.
        for d in CONSOLE_DEFAULTS {
            let s = SETTINGS.iter().find(|s| s.key == d.key).unwrap_or_else(|| panic!("{} is an option", d.key));
            assert_eq!(s.page, Page::Picture, "{}", d.key);
            assert!(!s.experimental() && !s.at_launch() && s.env.is_none(), "{}", d.key);
            let has = |v: f64| s.all_choices().iter().any(|c| c.value == v);
            assert!(has(d.series_s) && has(d.series_x), "{}", d.key);
            // A player's list is a part of the whole one, with larp's default or both consoles' own in it.
            assert!(s.choices.iter().all(|c| s.all_choices().contains(c)), "{}", d.key);
            let players = |v: f64| s.choices.iter().any(|c| c.value == v);
            assert!(d.larp.map_or(players(d.series_s) && players(d.series_x), players), "{}", d.key);
            assert!(d.known.is_none_or(|k| has(k.from)), "{}", d.key);
            assert!(d.larp.is_none_or(has), "{}", d.key);
        }
    }

    #[test]
    fn the_consoles_defaults_are_the_titles_own_as_its_first_settings_apply_gave_them() {
        let d = |key: &str| console_default(key).unwrap();
        // (Series S, Series X): only the ray-tracing structures differ.
        let both = |key: &str| (d(key).on(true), d(key).on(false));
        // What runs left at default: the title's own (the structures: Series S Low, Series X High), but larp's Low
        // soft shadows on both (1.4.1, as 1.3 to 1.4).
        let runs = |key: &str| (d(key).runs(true), d(key).runs(false));
        assert_eq!(runs("bvh_quality"), (0.0, 2.0));
        assert_eq!(runs("shadow_soft_shadows"), (0.0, 0.0));
        assert_eq!(runs("global_illumination_quality"), (1.0, 1.0));
        assert_eq!(d("bvh_quality").over(2.0), None);
        assert_eq!(d("bvh_quality").over(0.0), None);
        assert_eq!(d("shadow_soft_shadows").over(2.0), Some(0.0));
        assert_eq!(d("rt_local_shadows").over(2.0), None, "no larp default: the title's own");
        let larps: Vec<&str> = CONSOLE_DEFAULTS.iter().filter(|d| d.larp.is_some()).map(|d| d.key).collect();
        assert_eq!(larps, ["shadow_soft_shadows"]);
        assert_eq!(both("global_illumination_quality"), (1.0, 1.0));
        assert_eq!(both("bvh_quality"), (0.0, 2.0));
        assert_eq!(both("rt_directional_shadows"), (0.0, 0.0));
        assert_eq!(both("rt_local_shadows"), (0.0, 0.0));
        assert_eq!(both("rt_lod_light_shadows"), (0.0, 0.0));
        assert_eq!(both("rt_dynamic_shadows"), (1.0, 1.0));
        assert_eq!(both("shadow_soft_shadows"), (2.0, 2.0));
        assert!(console_default("water_quality").is_none() && mark("water_quality", 3.0).is_none());
    }

    #[test]
    fn f10_marks_the_values_no_console_runs_and_names_their_known_issues() {
        let short = |key: &str, v: f64| mark(key, v).map(Mark::short);
        // Either console's default: no mark (the structures: Series S's Low and Series X's High).
        assert_eq!(short("bvh_quality", 0.0), None);
        assert_eq!(short("bvh_quality", 2.0), None);
        assert_eq!(short("shadow_soft_shadows", 2.0), None, "the consoles' own High");
        assert_eq!(short("shadow_soft_shadows", 0.0), None, "larp's default Low");
        assert_eq!(short("rt_dynamic_shadows", 1.0), None);
        assert_eq!(short("global_illumination_quality", 1.0), None);
        // Neither: non-console.
        for (key, v) in [
            ("bvh_quality", 1.0),
            ("bvh_quality", 3.0),
            ("bvh_quality", 4.0),
            ("global_illumination_quality", 0.0),
            ("global_illumination_quality", 2.0),
            ("rt_dynamic_shadows", 0.0),
            ("rt_lod_light_shadows", 1.0),
            ("shadow_soft_shadows", 1.0),
            ("shadow_soft_shadows", 3.0),
        ] {
            assert_eq!(mark(key, v), Some(Mark::NonConsole), "{key} {v}");
        }
        // Neither, with a known issue.
        // (No issue number beside the value, owner 1.3.4: the description names it.)
        assert_eq!(short("global_illumination_quality", 3.0), Some("known issue"));
        for v in [1.0, 2.0, 3.0] {
            assert_eq!(short("rt_local_shadows", v), Some("known issue"), "{v}");
            assert_eq!(short("rt_directional_shadows", v), Some("known issue"), "{v}");
        }
        // In words; never "untested", which is the experimental rows'.
        assert_eq!(mark("rt_local_shadows", 2.0).unwrap().long(), "known issue #244: black 16 x 16 blocks in lamp shadows");
        assert_eq!(mark("global_illumination_quality", 3.0).unwrap().long(), "known issue PR #248: an 8 x 8 grid on cars and glass");
        assert_eq!(mark("rt_directional_shadows", 1.0).unwrap().long(), "known issue: hair casts no shadow in the sun");
        assert_eq!(Mark::NonConsole.long(), "non-console: neither Series S's nor Series X's default");
        // F10's question before it applies one (the launcher's says the same: launcher/RenderMarks.cs).
        assert_eq!(
            mark("rt_local_shadows", 1.0).unwrap().warning("Ray-traced local shadows", "medium"),
            "Ray-traced local shadows medium: known issue, black 16 x 16 blocks in lamp shadows. Not a console default. Apply anyway?"
        );
        assert_eq!(
            mark("rt_directional_shadows", 2.0).unwrap().warning("Ray-traced sun shadows", "high"),
            "Ray-traced sun shadows high: known issue, hair casts no shadow in the sun. Not a console default. Apply anyway?"
        );
        assert_eq!(Mark::NonConsole.warning("Ray-tracing structure quality", "ultra+"), "Ray-tracing structure quality ultra+: not a console default. Apply anyway?");
        for d in CONSOLE_DEFAULTS {
            for v in [0.0, 1.0, 2.0, 3.0, 4.0] {
                if let Some(m) = d.mark(v) {
                    assert!(!m.short().contains('#') && !m.warning("x", "y").contains('#'), "{} {v}: no issue number", d.key);
                }
            }
        }
        // Console tags where the consoles' defaults differ (the structures alone): Series S's Low, Series X's
        // High; a value neither uses has its mark instead; where both use one value, no tag.
        assert_eq!(console_tag("bvh_quality", 0.0), Some("Series S"));
        assert_eq!(console_tag("bvh_quality", 2.0), Some("Series X"));
        assert_eq!(console_tag("bvh_quality", 1.0), None);
        assert_eq!(console_tag("shadow_soft_shadows", 2.0), None);
        assert_eq!(console_tag("rt_local_shadows", 0.0), None);
        assert_eq!(console_tag("water_quality", 0.0), None);
        let tagged: Vec<&str> = CONSOLE_DEFAULTS.iter().filter(|d| d.tag(d.series_s).is_some()).map(|d| d.key).collect();
        assert_eq!(tagged, ["bvh_quality"]);
        for d in CONSOLE_DEFAULTS {
            let s = SETTINGS.iter().find(|s| s.key == d.key).unwrap();
            for c in s.all_choices() {
                if let Some(m) = d.mark(c.value) {
                    assert!(!m.short().contains("untested") && !m.long().contains("untested"), "{} {}", d.key, c.text);
                }
            }
        }
    }

    #[test]
    fn each_rows_about_text_says_its_consoles_defaults_and_known_issue() {
        for d in CONSOLE_DEFAULTS {
            let s = SETTINGS.iter().find(|s| s.key == d.key).unwrap();
            let text = |v: f64| s.all_choices().iter().find(|c| c.value == v).unwrap().text;
            let (sv, xv) = (text(d.series_s), text(d.series_x));
            let says = if sv == xv { format!("(Series S and X: {sv}") } else { format!("(Series S: {sv}, Series X: {xv})") };
            assert!(s.about.contains(&says), "{}: {says}", d.key);
            assert!(!s.about.contains("DEV=1"), "{}", d.key);
            // The two held at Low (1.3.1; the structures until 1.4) say so, and what Developer mode does; the others are not held.
            let held = HELD_BACK.iter().any(|(k, _)| *k == d.key);
            assert_eq!(s.about.contains("held"), held, "{}", d.key);
            assert_eq!(s.about.contains("are refused (Developer mode allows them"), held, "{}", d.key);
            if let Some(larp) = d.larp {
                let says = format!("larp's default: {}", text(larp));
                assert!(s.about.to_lowercase().contains(&says), "{}: {says}", d.key);
            }
            if let Some(k) = d.known {
                let named = if k.issue.is_empty() { "Known issue".to_owned() } else { format!("Known issue {}", k.issue) };
                assert!(s.about.contains(&named), "{}: {named}", d.key);
            }
        }
    }

    #[test]
    fn restart_options_are_in_the_file_and_the_menu() {
        let s = SETTINGS.iter().find(|s| s.key == "button_prompts").unwrap();
        assert!(matches!(s.when, When::Restart(_)) && !s.at_launch());
        let r = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        assert!(matches!(r.when, When::Restart(_)) && !r.at_launch());
    }
}
