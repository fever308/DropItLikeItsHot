//! The layer's settings for the title (`larp_game::settings`): the
//! settings file beside the saves, the values it gives put into the
//! title's settings blocks at the title's own points, and the menu over
//! the game that changes them (F10, [`input`]).
//!
//! How a value reaches the title: at the entry of every
//! `frame_settings_mgr_apply` ([`applying`]), the block the title is about
//! to make current gets every value of ours, so the boot apply has them
//! before anything reads them. What this run puts in is fixed at the start
//! for an option that takes effect at the next start. An option that takes
//! effect while the title runs is changed the way the title's menu pages
//! change a setting: at the entry of the condition of the settings
//! manager's update ([`asking`]), which the title asks every frame, a copy
//! of the current block with the new value goes to the manager's set. The set keeps it as
//! pending, which the update then commits through the apply, or, for a
//! field of the title's restart list, as restart-pending with a frame
//! reset asked for, which the render thread commits at its next frame
//! boundary before it makes the renderer's resources again
//! (`larp_game::settings::When::Reset`).
//!
//! An option the title takes only at its start is given at the launch by its
//! environment variable and is in neither the file nor the menu
//! (`larp_game::settings::Setting::at_launch`). The output size is read at the
//! start from either ([`resolution`]).

mod binds;
mod coherent;
mod controls;
mod file;
/// The F10 menu's hand-back of the input after it closes (nerr-kodachrome 6823f10).
mod handback;
mod menu;
pub mod resolution;
mod script;

use std::path::{Path, PathBuf};

/// Whether the settings menu (F10) is open and has the input (the map's mouse leaves it alone).
pub fn is_open() -> bool {
    crate::modules::gameinput::f10_open()
}

/// A window message, for F10's key capture: a key's or mouse button's press while it listens is
/// kept, so a tap shorter than a poll is not missed (`binds::Taps`). Only noted: the message goes
/// on to the window as before.
pub(crate) fn note_window_message(message: u32, wparam: usize, lparam: isize) {
    binds::TAPS.note(message, wparam, lparam);
}
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use larp_game::hooks::SettingsManager;
use larp_game::settings::{BLOCK_SIZE, DsKnob, Extra, Kind, Mark, PadPart, Perf, RtKnob, SETTINGS, Setting, Target, When, World, size, size_of};

pub use menu::{BACK, CONFIRM, DEFAULT, DOWN, FIRST_PERSON, LEFT, NEXT_PAGE, PREV_PAGE, RIGHT, TOGGLE, UP, input};

/// An option's value: one of its choices, or `None`, the title's own (the
/// layer's, for one of the layer's options).
type Pick = Option<usize>;

struct Opt {
    def: &'static Setting,
    /// The file's value.
    wanted: Pick,
    /// What this run puts into the title: the file's value at the start for
    /// an option that takes effect at the next start, the last one given to
    /// the title for one that takes effect at once.
    running: Pick,
    /// A change of an option that takes effect at once, waiting for the
    /// manager's next update.
    queued: Option<Pick>,
    /// The title's own value as its blocks carry it where ours is not in
    /// them (read at its first apply for every option).
    title: Option<f64>,
    /// The environment's value, when a variable fixes the option: its text
    /// and the number.
    env: Option<(String, f64)>,
}

impl Opt {
    /// The number this run writes, if any.
    fn written(&self) -> Option<f64> {
        self.env
            .as_ref()
            .map(|e| e.1)
            .or_else(|| self.running.map(|i| self.def.choices[i].value))
    }

    /// When a change takes effect in this run. One of the layer's own
    /// options does not go through the title's settings manager. The HDR
    /// tone mapper waits for the next start in a run that did not read its
    /// shaders (`hdr`, `larp_gpu::tonemap::shaders_read`): then nothing would
    /// read what it sets (with HDR off, a start with HDR on).
    fn when(&self, live: bool, hdr: coherent::Hdr) -> When {
        match self.def.when {
            When::Now if self.def.target == (Target::HdrTonemap { field: 0 }) && !hdr.tone_mapping => {
                When::Restart(if hdr.on { coherent::TONE_MAPPER_RESTART } else { coherent::TONE_MAPPER_NEEDS_HDR })
            }
            When::Now | When::Reset if !live && self.def.target.in_block() => {
                When::Start("no hook of the condition of the settings manager's update")
            }
            // The density hooks are placed at the start only for a density under 100%.
            When::Now if matches!(self.def.target, Target::World(World::CrowdDensity | World::TrafficDensity)) && !crate::population::tried() => {
                When::Restart(crate::population::RESTART)
            }
            When::Reset
                if matches!(self.def.target, Target::Upscaler | Target::UpscalerScale | Target::OwnScale) && !larp_gpu::dlss::live() =>
            {
                When::Start("neither DLSS nor FSR is there, or no hook of the title's frame reset")
            }
            w => w,
        }
    }

    fn text(&self, pick: Pick) -> String {
        match pick {
            Some(i) => self.def.choices[i].text.to_owned(),
            None if let Some(ours) = self.def.target.layer_default() => format!("default ({ours})"),
            None => match self.title {
                // A value `floor` raises is not the title's: say what runs.
                Some(v) => match floor(self.def.key, None, v) {
                    Some(ours) => format!("default ({})", self.number(ours)),
                    None => format!("title ({})", self.number(v)),
                },
                None => "title".to_owned(),
            },
        }
    }

    /// [`Opt::text`] with F10's mark beside a value no console runs by default
    /// (`larp_game::settings::mark`: `medium (known issue)`, `ultra+ (non-console)`), or the console's
    /// tag beside a console's own where the two consoles' differ (`larp_game::settings::console_tag`:
    /// `low (Series S)`, `high (Series X)`); a value left at default is the console's own and is not
    /// marked.
    fn shown(&self, pick: Pick) -> String {
        let text = self.text(pick);
        if let Some(m) = self.mark(pick) {
            return format!("{text} ({})", m.short());
        }
        match pick.and_then(|i| larp_game::settings::console_tag(self.def.key, self.def.choices[i].value)) {
            Some(tag) => format!("{text} ({tag})"),
            None => text,
        }
    }

    /// The mark of `pick` ([`Opt::shown`]).
    fn mark(&self, pick: Pick) -> Option<Mark> {
        larp_game::settings::mark(self.def.key, self.def.choices[pick?].value)
    }

    /// A number as its choice's text if one has it (in the title's whole list: a held option's title
    /// value, such as the structures' High on Series X, is named too).
    fn number(&self, v: f64) -> String {
        if let Some(c) = self.def.all_choices().iter().find(|c| (c.value - v).abs() < 1e-4) {
            return c.text.to_owned();
        }
        if let Target::OutputSize { .. } = self.def.target {
            let (w, h) = size_of(v);
            return format!("{w}x{h}");
        }
        let t = format!("{v:.3}");
        t.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

struct State {
    path: PathBuf,
    file: file::File,
    opts: Vec<Opt>,
    menu: menu::Menu,
    /// The title's settings manager as the hooks found it, and whether its
    /// update is hooked (changes at once).
    manager: Option<&'static SettingsManager>,
    live: bool,
    /// The title's first apply was seen.
    applied: bool,
    /// This run's HDR output and tone mapping, fixed at the start.
    hdr: coherent::Hdr,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// A change waits for the manager's update: the one thing the update's
/// hook reads while none does.
static QUEUED: AtomicBool = AtomicBool::new(false);
/// The title's settings manager update's condition was hooked: a change made while the title
/// runs takes effect at once, and [`asking`] runs every frame (the LOD scale's hold rides on it).
static LIVE: AtomicBool = AtomicBool::new(false);
/// The world LOD scale the `lod_scale` option asked for, as f32 bits (`0` = nothing asked): the
/// title's LOD start-up stores 1.0 over it and a subsystem init 0.0, and its per-frame consumer
/// divides by it, so [`lod_scale_once`] puts the asked value back (larpcity/larp #1937, deebsy).
static LOD_WANT: AtomicU32 = AtomicU32::new(0);
/// Where the title keeps that scale in the image (the table's global; `0` until `apps/larp`
/// `hooks.rs` `lod_scale` installed it).
static LOD_SCALE_AT: AtomicUsize = AtomicUsize::new(0);
/// Corrections said so far, to the log's sixteen lines a run.
static LOD_SAID: AtomicU8 = AtomicU8::new(0);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The choice of `s` whose text is `value` (any case) or whose number it
/// is; `Some(None)` for `default`, `None` if it is neither.
fn parse(s: &Setting, value: &str) -> Option<Pick> {
    if value.eq_ignore_ascii_case("default") {
        return Some(None);
    }
    if let Some(i) = s
        .choices
        .iter()
        .position(|c| c.text.eq_ignore_ascii_case(value))
    {
        return Some(Some(i));
    }
    // Any other size `resolution` takes (`1440p`, `3441x1441`): the run's list has it
    // (`resolution::setting`).
    if matches!(s.target, Target::OutputSize { .. }) {
        let ((w, h), _) = resolution::resolve(value).ok()?;
        return s.choices.iter().position(|c| c.text != "auto" && c.value == size(w, h)).map(Some);
    }
    let n = value.parse::<f64>().ok()?;
    s.choices
        .iter()
        .position(|c| (c.value - n).abs() < 1e-4)
        .map(Some)
}

/// The value of `s`'s choice named `text`, case and `_`/`-` for spaces
/// left aside (`ultra_performance` is "ultra performance"; larp-frontier's).
fn choice_named(s: &Setting, text: &str) -> Option<f64> {
    let name = text.trim().replace(['_', '-'], " ");
    s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(&name)).map(|c| c.value)
}

#[cfg(test)]
#[test]
fn upscaler_scale_takes_a_mode_name() {
    let s = SETTINGS.iter().find(|s| s.key == "upscaler_mode").unwrap();
    assert_eq!(choice_named(s, "Quality"), Some(2.0 / 3.0));
    assert_eq!(choice_named(s, " ultra_performance "), Some(1.0 / 3.0));
    assert_eq!(choice_named(s, "dlaa"), Some(1.0));
    assert_eq!(choice_named(s, "0.5"), None);
}

#[cfg(test)]
#[test]
fn upscaler_auto_exposure_reads_off_and_on_from_the_file() {
    let s = SETTINGS.iter().find(|s| s.key == "upscaler_auto_exposure").unwrap();
    assert_eq!(parse(s, "off"), Some(Some(0)));
    assert_eq!(parse(s, "ON"), Some(Some(1)));
    assert_eq!(parse(s, "1"), Some(Some(1)));
    assert_eq!(parse(s, "default"), Some(None));
    assert_eq!(parse(s, "maybe"), None);
}

#[cfg(test)]
#[test]
fn the_frame_generators_old_values_keep_their_generators() {
    // Players see "Skodar" and "DLSS"; settings.ini keeps `skodar` (5) and `dlss` (1), as before.
    let s = SETTINGS.iter().find(|s| s.key == "frame_generator").unwrap();
    let value = |text: &str| parse(s, text).flatten().map(|i| s.choices[i].value);
    assert_eq!(value("skodar"), Some(5.0));
    assert_eq!(value("Skodar"), Some(5.0));
    assert_eq!(value("dlss"), Some(1.0));
    assert_eq!(value("fsr"), Some(2.0));
    assert_eq!(value("5"), Some(5.0));
    assert_eq!(parse(s, "default"), Some(None));
}

/// A World option's value from text (its variable; Skodar's spellings): a weather or season by
/// its name, `0`, `off` or `game` for the game's own; an hour as `13`, `13:00` or `1300`;
/// minutes (`5`, `5 min`) or a multiple (`0.5`, `0.5x`) as a choice's text, its first word or
/// its number.
fn world_value(s: &Setting, w: World, text: &str) -> Option<f64> {
    let t = text.trim();
    let named = || s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(t)).map(|c| c.value);
    let games = |words: &[&str]| words.iter().any(|g| t.eq_ignore_ascii_case(g));
    match w {
        World::Weather | World::Season if games(&["0", "off", "game", "the game's"]) => Some(0.0),
        World::Weather | World::Season => named(),
        World::TimeOfDay if games(&["off", "game", "the game's", "the game's clock"]) => Some(0.0),
        World::TimeOfDay => {
            let hour = if t.len() == 4 && !t.contains(':') { &t[..2] } else { t.split(':').next().unwrap_or("") };
            hour.parse::<u32>().ok().filter(|h| *h < 24).map(|h| f64::from(h) + 1.0)
        }
        World::WeatherHold | World::DayLength | World::FieldOfView => {
            let n = t.trim_end_matches(['x', 'X']).trim();
            s.choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(t) || c.text.split(' ').next().is_some_and(|w| w.eq_ignore_ascii_case(t)))
                .or_else(|| n.parse::<f64>().ok().and_then(|v| s.choices.iter().find(|c| (c.value - v).abs() < 1e-6)))
                .map(|c| c.value)
        }
        World::HideCursor => named(),
        World::CrowdDensity | World::TrafficDensity => density(t),
    }
}

/// A density's variable: a choice's text (`50%`), a percent (`60`, `60%`) or a share (`0.6`), 25%
/// to 100% (`larp_hle::population`); `off`, `game` or `default` for the game's own.
fn density(t: &str) -> Option<f64> {
    if ["off", "game", "the game's", "default"].iter().any(|g| t.eq_ignore_ascii_case(g)) {
        return Some(1.0);
    }
    let number = t.strip_suffix('%').unwrap_or(t).trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
    let share = if t.ends_with('%') || number > 1.0 { number / 100.0 } else { number };
    (f64::from(crate::population::LOWEST)..=1.0).contains(&share).then_some(share)
}

#[cfg(test)]
#[test]
fn world_options_take_skodars_spellings() {
    let of = |key: &str, text: &str| {
        let s = SETTINGS.iter().find(|s| s.key == key).unwrap();
        let Target::World(w) = s.target else { panic!("{key}") };
        world_value(s, w, text)
    };
    assert_eq!(of("time_of_day", "13"), Some(14.0));
    assert_eq!(of("time_of_day", "13:00"), Some(14.0));
    assert_eq!(of("time_of_day", "1300"), Some(14.0));
    assert_eq!(of("time_of_day", "0"), Some(1.0));
    assert_eq!(of("time_of_day", "game"), Some(0.0));
    assert_eq!(of("time_of_day", "24"), None);
    assert_eq!(of("weather_hold", "5"), Some(5.0));
    assert_eq!(of("weather_hold", "5 min"), Some(5.0));
    assert_eq!(of("weather_hold", "until cleared"), Some(0.0));
    assert_eq!(of("weather_hold", "7"), None);
    assert_eq!(of("day_length", "0.5"), Some(0.5));
    assert_eq!(of("day_length", "0.5x"), Some(0.5));
    assert_eq!(of("day_length", "3"), None);
    assert_eq!(of("field_of_view", "1.25x"), Some(1.25));
    assert_eq!(of("field_of_view", "1.25"), Some(1.25));
    assert_eq!(of("field_of_view", "1.5"), None);
    assert_eq!(of("weather", "Rain"), Some(6.0));
    assert_eq!(of("weather", "off"), Some(0.0));
    assert_eq!(of("weather", "snow"), None);
    assert_eq!(of("season", "winter"), Some(1.0));
    assert_eq!(of("crowd_density", "50%"), Some(0.5));
    assert_eq!(of("crowd_density", "60"), Some(0.6));
    assert_eq!(of("crowd_density", "0.6"), Some(0.6));
    assert_eq!(of("traffic_density", " 25 % "), Some(0.25));
    assert_eq!(of("traffic_density", "100%"), Some(1.0));
    assert_eq!(of("traffic_density", "1"), Some(1.0));
    assert_eq!(of("traffic_density", "game"), Some(1.0));
    assert_eq!(of("traffic_density", "10%"), None);
    assert_eq!(of("traffic_density", "150%"), None);
    assert_eq!(of("traffic_density", "0"), None);
    assert_eq!(of("traffic_density", "lots"), None);
}

/// The environment's value for `s`, if a variable fixes it.
fn env(s: &Setting) -> Option<(String, f64)> {
    let var = s.env?;
    let text = if matches!(s.target, Target::OutputSize { .. }) {
        ["LARP_NATIVE_OUTPUT", "LARP_NATIVE_SIZE", var]
            .into_iter()
            .find_map(|name| std::env::var(name).ok())?
    } else {
        std::env::var(var).ok()?
    };
    let value = match s.target {
        // A part of the output's size, or a mode's name (`quality`, `ultra_performance`, `dlaa`).
        Target::UpscalerScale => within(var, &text, 0.33, 1.0, true).or_else(|| choice_named(s, &text)),
        // A part of the output's size (1 native), or a choice's text (`1/1`, `2/3`).
        Target::OwnScale => {
            s.choices.iter().find(|c| c.text == text.trim()).map(|c| c.value).or_else(|| within(var, &text, 0.33, 1.0, true))
        }
        // The frame rate cap: the choices' range (larp_gpu::frame's clock follows it above 60).
        Target::Field { .. } => within(var, &text, 30.0, 300.0, true).map(f64::round),
        // One of the option's own values, by its text, or its number; off
        // also leaves the title's upscaler unhooked
        // (`larp_gpu::dlss::wanted`).
        Target::Upscaler | Target::FrameGenerator => match text.trim() {
            "0" if s.target == Target::Upscaler => Some(0.0),
            "1" => Some(1.0),
            "2" => Some(2.0),
            "3" => Some(3.0),
            "4" => Some(4.0),
            "5" if s.target == Target::FrameGenerator => Some(5.0),
            // The larp-framegen build's name for Skodar.
            t if s.target == Target::FrameGenerator && t.eq_ignore_ascii_case("streamline") => Some(5.0),
            t => s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(t)).map(|c| c.value),
        },
        // A strength from 0 to 1, or off.
        Target::Sharpening => match text.trim() {
            t if t.eq_ignore_ascii_case("off") => Some(0.0),
            _ => within(var, &text, 0.0, 1.0, false),
        },
        Target::Exposure => match text.trim() {
            t if t.eq_ignore_ascii_case("off") => Some(0.0),
            _ => within(var, &text, -2.0, 2.0, false),
        },
        // One of the option's own values, by its text.
        Target::HudPlacement | Target::HudScale | Target::Reflex => s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(text.trim())).map(|c| c.value),
        Target::FrameGeneration => frame_generation_env(s, &text),
        // Any size `resolution` takes; an unusable one leaves auto.
        Target::OutputSize { .. } => match resolution::resolve(&text) {
            Ok(((w, h), _)) => Some(size(w, h)),
            Err(why) => {
                tracing::warn!("settings: {var}={text}: {why}; resolution auto is used");
                None
            }
        },
        // The levels down, 0 to 2 (0 or 1 for a switch), or one of the
        // option's own values.
        Target::TextureDetail | Target::FirstPerson => match text.trim() {
            "0" => Some(0.0),
            "1" => Some(1.0),
            "2" if s.target == Target::TextureDetail => Some(2.0),
            t => s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(t)).map(|c| c.value),
        },
        Target::Extra(Extra::FirstPersonFov) => match text.trim() {
            t if ["game", "title", "default", "off", "0"].iter().any(|w| t.eq_ignore_ascii_case(w)) => Some(0.0),
            t => t.parse::<f64>().ok().filter(|v| (70.0..=120.0).contains(v)),
        },
        Target::NvapiCvv
        | Target::Extra(Extra::ExitGame)
        | Target::MfgUnlock
        | Target::World(World::HideCursor)
        | Target::Pad(PadPart::FirstPersonHold)
        | Target::UpscalerAutoExposure => {
            match text.trim().to_ascii_lowercase().as_str() {
                "0" | "off" | "false" | "no" => Some(0.0),
                "1" | "on" | "true" | "yes" => Some(1.0),
                _ => None,
            }
        }
        Target::World(w) => world_value(s, w, &text),
        // What reads the pads' variables at the start takes their own spellings (`ps`, `#RRGGBB`, `2`):
        // any text goes, as one of the choices where it is one.
        Target::Pad(_) => Some(s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(text.trim())).map_or(-1.0, |c| c.value)),
        // Any locale tag: the language's reader (`crate::modules::language`) takes the variable itself.
        Target::Extra(Extra::GameLanguage) => {
            Some(s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(text.trim())).map_or(-1.0, |c| c.value))
        }
        // `primary`, a number, or (the variable's own) a device name, which `larp_gpu::monitor` reads itself.
        Target::Monitor => match text.trim() {
            t if t.eq_ignore_ascii_case("primary") => Some(0.0),
            t => Some(t.parse::<u32>().map_or(-1.0, f64::from)),
        },
        // Any text goes: `larp_gpu::framecap` reads the variable itself (`auto`, `off`, 30 to 360).
        Target::FrameCap | Target::FramePacing => {
            Some(s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(text.trim())).map_or(-1.0, |c| c.value))
        }
        // A tone mapper by its name, or a number.
        Target::HdrTonemap { field: 0 } => {
            let t = text.trim().to_ascii_lowercase();
            if t == "off" {
                Some(-1.0)
            } else {
                larp_gpu::tonemap::tone_mapper_of(&t).map(f64::from).or_else(|| t.parse::<f64>().ok().filter(|v| (-1.0..=4.0).contains(v)))
            }
        }
        // The peak: `display` or nits.
        Target::HdrTonemap { field: 1 } => match text.trim() {
            t if t.eq_ignore_ascii_case("display") || t == "0" => Some(0.0),
            t => t.parse::<f64>().ok().filter(|v| (200.0..=4000.0).contains(v)),
        },
        Target::HdrTonemap { field: 2 } => text.trim().parse::<f64>().ok().filter(|v| (80.0..=500.0).contains(v)),
        Target::HdrTonemap { .. } => text.trim().parse::<f64>().ok().filter(|v| v.is_finite() && (0.0..=4.0).contains(v)),
        Target::VramLimit => match text.trim().trim_end_matches('%') {
            "0" | "off" => Some(0.0),
            t => t.parse::<f64>().ok().filter(|v| (50.0..=90.0).contains(v)),
        },
        // MiB, or `auto` (the cap on every card), which `larp_gpu::mips` reads itself.
        Target::KeptTextures => Some(text.trim().parse::<u32>().map_or(-1.0, f64::from)),
        Target::KeptAutoCap => match text.trim() {
            "0" | "off" => Some(0.0),
            _ => Some(1.0),
        },
        Target::DualSense(knob) => ds_value(knob, &text),
        Target::RtTuning(RtKnob::Clarity) => match text.trim().to_ascii_lowercase().as_str() {
            "0" | "off" => Some(0.0),
            "1" | "crisp" => Some(1.0),
            "2" | "raw" | "rr_passthrough" | "rr" => Some(2.0),
            "3" | "gi" => Some(3.0),
            "4" | "max" => Some(4.0),
            "5" | "auto" => Some(5.0),
            _ => None,
        },
        Target::RtTuning(RtKnob::HighPlus) => match text.trim().to_ascii_lowercase().as_str() {
            "0" | "off" | "false" | "no" => Some(0.0),
            "1" | "on" | "true" | "yes" => Some(1.0),
            _ => None,
        },
        // No variable.
        Target::Perf(_) | Target::Launcher => None,
    };
    match value {
        Some(v) => Some((text.trim().to_owned(), v)),
        None => {
            larp_core::sense::fixed(var, &text, &format!("not a value of {} ({})", s.key, file::values(s)), "settings.ini's");
            None
        }
    }
}

/// A DualSense page knob's variable (StrangerIX's spellings): `on`/`off`/`1`/`0` for a switch; a number
/// (`+8 dB`, `-2`, `35%`) for the rest, where a percent row also takes a share without `%` (`0.35`).
fn ds_value(knob: DsKnob, text: &str) -> Option<f64> {
    let t = text.trim();
    match knob {
        DsKnob::MenuQuiet
        | DsKnob::HapticsSoftening
        | DsKnob::TriggerResistance
        | DsKnob::TriggerBuzz
        | DsKnob::SpeedLimiter
        | DsKnob::BrakeClick
        | DsKnob::DebugLog
        | DsKnob::DebugPictures
        | DsKnob::BtHaptics => match t.to_ascii_lowercase().as_str() {
            "1" | "on" | "true" | "yes" => Some(1.0),
            "0" | "off" | "false" | "no" => Some(0.0),
            _ => None,
        },
        DsKnob::HapticsBoost | DsKnob::Turbulence if t.eq_ignore_ascii_case("off") => Some(0.0),
        DsKnob::Comfort | DsKnob::HapticsBoost | DsKnob::Turbulence | DsKnob::MotorRumble | DsKnob::RumbleBoost => {
            let percent = t.ends_with('%');
            let v = t.trim_end_matches('%').trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)?;
            Some(if percent { v } else { v * 100.0 })
        }
        DsKnob::Strength | DsKnob::HapticsVolume | DsKnob::ClassForce(_) | DsKnob::FootForce => {
            t.trim_end_matches("dB").trim().trim_start_matches('+').parse::<f64>().ok().filter(|v| v.is_finite())
        }
    }
}

#[cfg(test)]
#[test]
fn dualsense_variables_read_in_their_own_spellings() {
    assert_eq!(ds_value(DsKnob::MenuQuiet, "0"), Some(0.0));
    assert_eq!(ds_value(DsKnob::BtHaptics, "1"), Some(1.0));
    assert_eq!(ds_value(DsKnob::BtHaptics, "off"), Some(0.0));
    assert_eq!(ds_value(DsKnob::DebugLog, " 1 "), Some(1.0));
    assert_eq!(ds_value(DsKnob::Comfort, "0.35"), Some(35.0));
    assert_eq!(ds_value(DsKnob::Comfort, "35%"), Some(35.0));
    assert_eq!(ds_value(DsKnob::Turbulence, "1"), Some(100.0));
    assert_eq!(ds_value(DsKnob::HapticsVolume, "+8 dB"), Some(8.0));
    assert_eq!(ds_value(DsKnob::FootForce, "-3"), Some(-3.0));
    assert_eq!(ds_value(DsKnob::MotorRumble, "lots"), None);
    assert_eq!(ds_value(DsKnob::RumbleBoost, "150%"), Some(150.0));
    assert_eq!(ds_value(DsKnob::RumbleBoost, "2"), Some(200.0));
    // Every choice of every DualSense row reads back as its own value.
    for s in SETTINGS.iter() {
        if let Target::DualSense(knob) = s.target {
            for choice in s.choices {
                assert_eq!(ds_value(knob, choice.text), Some(choice.value), "{} {}", s.key, choice.text);
            }
        }
    }
}

/// The number `text` of variable `var` within `lo..=hi`, clamped to it with a line; `None` (the
/// option's other source) for no number, and for zero or less where `positive` (a size or a rate).
fn within(var: &str, text: &str, lo: f64, hi: f64, positive: bool) -> Option<f64> {
    let v = text.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
    if positive && v <= 0.0 {
        return None;
    }
    let held = v.clamp(lo, hi);
    if held != v {
        larp_core::sense::fixed(var, text.trim(), &format!("outside {lo} to {hi}"), held);
    }
    Some(held)
}

#[cfg(test)]
#[test]
fn numbers_from_the_environment_are_held_to_their_range() {
    assert_eq!(within("LARP_UPSCALER_SCALE", "0.5", 0.33, 1.0, true), Some(0.5));
    assert_eq!(within("LARP_UPSCALER_SCALE", "0.1", 0.33, 1.0, true), Some(0.33));
    assert_eq!(within("LARP_UPSCALER_SCALE", "2", 0.33, 1.0, true), Some(1.0));
    assert_eq!(within("LARP_UPSCALER_SCALE", "0", 0.33, 1.0, true), None);
    assert_eq!(within("LARP_FRAME_RATE", "-30", 30.0, 300.0, true), None);
    assert_eq!(within("LARP_FRAME_RATE", "5000", 30.0, 300.0, true), Some(300.0));
    assert_eq!(within("LARP_FRAME_RATE", "10", 30.0, 300.0, true), Some(30.0));
    assert_eq!(within("LARP_EXPOSURE", "-9", -2.0, 2.0, false), Some(-2.0));
    assert_eq!(within("LARP_SHARPENING", "nan", 0.0, 1.0, false), None);
    assert_eq!(within("LARP_SHARPENING", "lots", 0.0, 1.0, false), None);
}

/// The layer's options that depend on each other made coherent ([`coherent::coherent`]) from what
/// the file and the environment ask (frame generation runs with the upscaler off too, from the game's
/// TAA, larp-dilih 1.3). With `apply` (a change in F10) a changed value goes to the layer.
/// shortcut: a frame generation fixed by the environment and turned off here comes back as the
/// file's value, not the variable's, when the upscaler is turned on again in F10; keep the
/// variable's apart if that ever matters.
fn cohere(opts: &mut [Opt], apply: bool) {
    let find = |t: Target| opts.iter().position(|o| o.def.target == t);
    let (Some(u), Some(s), Some(f), Some(g)) =
        (find(Target::Upscaler), find(Target::UpscalerScale), find(Target::FrameGeneration), find(Target::FrameGenerator))
    else {
        return;
    };
    let asked = |o: &Opt| o.env.as_ref().map(|e| e.1).or_else(|| o.wanted.map(|i| o.def.choices[i].value));
    let frames = asked(&opts[f]);
    let runs = coherent::coherent(coherent::Asked {
        upscaler: asked(&opts[u]),
        scale: asked(&opts[s]),
        frames,
        generator: asked(&opts[g]),
    });
    let o = &mut opts[f];
    let was = o.written();
    if runs.frames != frames {
        o.env = None;
        o.running = runs.frames.and_then(|v| o.def.choices.iter().position(|c| c.value == v));
    } else if o.env.is_none() {
        o.running = o.wanted;
    }
    if apply && o.written() != was {
        ours(o.def.target, o.written());
    }
}

/// Gives the layer the value of one of its own options that takes effect
/// while the title runs (`None`: its default); nothing for the others.
fn ours(target: Target, value: Option<f64>) {
    use larp_gpu::reflex::{self, Mode};
    match target {
        Target::Reflex => reflex::set(match value {
            Some(0.0) => Mode::Off,
            Some(1.0) => Mode::On,
            Some(2.0) => Mode::Boost,
            // Default: off, as on the driver held the update thread so long the
            // card stood idle 1.3 ms more a frame (PERF-GF-*); but on with frame
            // generation, which adds latency Reflex wins back (applied after it).
            _ if larp_gpu::dlssfg::asked() > 0 => Mode::On,
            _ => Mode::Off,
        }),
        Target::FrameGeneration => {
            larp_gpu::dlssfg::ask(value.unwrap_or(0.0) as u32);
        }
        Target::Upscaler => larp_gpu::dlss::ask_upscaler(value.map(|v| v as u32)),
        Target::UpscalerScale => larp_gpu::dlss::ask_scale(value.unwrap_or(0.5)),
        Target::OwnScale => larp_gpu::dlss::ask_own_scale(value),
        Target::Sharpening => larp_gpu::sharpen::ask(value.unwrap_or(0.0)),
        // Read once, at the upscaler's first frame; the variable there wins. Off by default (1.3).
        Target::UpscalerAutoExposure => larp_gpu::dlss::ask_auto_exposure(value == Some(1.0)),
        Target::Exposure => larp_gpu::planes::ask_exposure(value.unwrap_or(0.0)),
        Target::HudPlacement => larp_gpu::hud_layout::ask_placement(value.unwrap_or(0.0)),
        Target::HudScale => larp_gpu::hud_layout::ask_scale(value.unwrap_or(1.0)),
        Target::FrameGenerator => larp_gpu::dlssfg::ask_generator(value.map(|v| v as u32)),
        Target::TextureDetail => larp_gpu::cardmem::ask_texture_drop(value.unwrap_or(0.0) as u32),
        Target::FirstPerson => crate::firstperson::set(value == Some(1.0)),
        Target::NvapiCvv => larp_gpu::nvapi::ask(value.is_some_and(|v| v >= 0.5)),
        Target::Extra(Extra::FirstPersonFov) => crate::firstperson::set_fov(value.map(|v| v as f32)),
        Target::Pad(PadPart::FirstPersonHold) => crate::modules::gameinput::set_view_hold(value == Some(1.0)),
        Target::Perf(part) => {
            use larp_gpu::overlay::perf;
            match part {
                Perf::Position => perf::ask_position(value.unwrap_or(0.0) as u32),
                Perf::Size => perf::ask_size(value.unwrap_or(100.0) as u32),
                Perf::Layout => perf::ask_layout(value == Some(1.0)),
                Perf::Background => perf::ask_background(value == Some(1.0)),
                Perf::Theme => larp_gpu::overlay::theme::ask_theme(value.unwrap_or(0.0) as u32),
                Perf::Accent => larp_gpu::overlay::theme::ask_accent(value.unwrap_or(0.0) as u32),
            }
        }
        // Read when the window is made; -1: the variable's device name, read there.
        Target::Monitor => larp_gpu::monitor::ask(value.filter(|v| *v >= 0.0).map_or(0, |v| v as u32)),
        Target::MfgUnlock => larp_gpu::mfg_unlock::set(value == Some(1.0)),
        // Read at the first present; the variables there win.
        Target::FrameCap => larp_gpu::framecap::ask_cap(match value {
            Some(1.0) => Some("auto".to_owned()),
            Some(v) if v >= 30.0 => Some(format!("{v}")),
            _ => None,
        }),
        // Off unless `cap` or `smooth` is chosen: "default" (None) is off since dilih-stable 1.4.1 (owner).
        Target::FramePacing => larp_gpu::framecap::ask_pacing(match value {
            Some(0.0) => larp_gpu::framecap::Pacing::Cap,
            Some(1.0) => larp_gpu::framecap::Pacing::Smooth,
            _ => larp_gpu::framecap::Pacing::Off,
        }),
        Target::HdrTonemap { field } => larp_gpu::tonemap::ask(field, value),
        Target::VramLimit => larp_gpu::cardmem::ask_percent(value.map_or(0, |v| v as u32)),
        Target::KeptTextures => larp_gpu::mips::ask_kept(value.filter(|v| *v >= 0.0).map(|v| v as u64)),
        Target::KeptAutoCap => larp_gpu::mips::ask_auto_cap(value != Some(0.0)),
        // Read at the start ([`chosen`]); the launcher's, by the launcher.
        Target::World(w) => match w {
            World::Weather => crate::world::ask_weather(value),
            World::Season => crate::world::ask_season(value),
            World::WeatherHold => crate::world::ask_hold(value),
            World::TimeOfDay => crate::world::ask_time(value),
            World::DayLength => crate::world::ask_day(value),
            World::FieldOfView => crate::world::ask_fov(value),
            World::HideCursor => crate::modules::gameinput::mnk::HIDE_CURSOR.store(value == Some(1.0), Ordering::Relaxed),
            World::CrowdDensity => crate::population::set_crowd(value.map(|v| v as f32)),
            World::TrafficDensity => crate::population::set_traffic(value.map(|v| v as f32)),
        },
        Target::DualSense(knob) => crate::modules::gameinput::ds_knob(knob, value),
        // off by default since 1.4.1 (owner; crisp, 1.4's default, is a choice).
        Target::RtTuning(RtKnob::Clarity) => crate::rt_clarity::set(crate::rt_clarity::Mode::from_u8(value.unwrap_or(0.0) as u8)),
        Target::RtTuning(RtKnob::HighPlus) => crate::rt_clarity::set_high_plus(value == Some(1.0)),
        Target::Pad(_)
        | Target::Launcher
        | Target::Extra(Extra::ExitGame | Extra::GameLanguage)
        | Target::Field { .. }
        | Target::OutputSize { .. } => {}
    }
}

/// How one of the layer's own options stands, where it can say: a line
/// for the menu, empty with nothing to say.
fn ours_status(target: Target) -> String {
    match target {
        Target::Reflex => larp_gpu::reflex::status(),
        Target::FrameGeneration => larp_gpu::dlssfg::status(),
        Target::Upscaler | Target::UpscalerScale => larp_gpu::dlss::status(),
        Target::OwnScale => larp_gpu::dlss::own_scale_status(),
        Target::Sharpening => larp_gpu::sharpen::status(),
        Target::UpscalerAutoExposure => String::new(),
        Target::Exposure => larp_gpu::planes::exposure_status(),
        Target::HudPlacement | Target::HudScale => String::new(),
        Target::FrameGenerator => larp_gpu::dlssfg::status(),
        Target::TextureDetail => larp_gpu::cardmem::texture_drop_status(),
        Target::NvapiCvv => larp_gpu::nvapi::status(),
        Target::FirstPerson | Target::Field { .. } | Target::OutputSize { .. } | Target::Perf(_) | Target::Pad(_) => String::new(),
        Target::DualSense(_) => String::new(),
        Target::RtTuning(_) => crate::rt_clarity::status(),
        Target::Extra(_) | Target::Launcher | Target::World(World::HideCursor) => String::new(),
        Target::World(World::Weather | World::Season | World::WeatherHold) => crate::world::status(crate::world::Line::Weather),
        Target::World(World::TimeOfDay) => crate::world::status(crate::world::Line::Time),
        Target::World(World::DayLength) => crate::world::status(crate::world::Line::Day),
        Target::World(World::FieldOfView) => crate::world::status(crate::world::Line::Fov),
        Target::World(World::CrowdDensity) => crate::population::crowd_status(),
        Target::World(World::TrafficDensity) => crate::population::traffic_status(),
        Target::MfgUnlock => larp_gpu::mfg_unlock::status(),
        Target::Monitor
        | Target::FrameCap
        | Target::FramePacing => String::new(),
        Target::HdrTonemap { .. } => larp_gpu::tonemap::status(),
        Target::VramLimit | Target::KeptTextures | Target::KeptAutoCap => String::new(),
    }
}

/// Writes the file's text, through a new file put in its place.
fn save(path: &Path, text: &str) -> std::io::Result<()> {
    let new = path.with_extension("ini.new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, path)
}

/// The HDR tone mapping's options (`hdr_tonemap`, `hdr_peak_nits`, the
/// grading) from the settings file at `path`, ahead of [`load`]: the
/// replacement shaders' folder is read before the title's settings are
/// (`larp_gpu::shader_replace`, `run.rs`), and whether it takes the tone
/// mapping's `<hash>.<stage>.hdr.dxil` is decided there, once
/// (`larp_gpu::tonemap::wanted`). Without this a tone mapper chosen in
/// settings.ini (the launcher, F10) came too late and never turned on; only
/// `LARP_HDR_TONEMAP` did (issue #257). Gives them to `larp_gpu::tonemap`
/// as [`load`] does later (it gives them again, with the same values); an
/// option a variable fixes is left to it (`LARP_HDR_TONEMAP` wins over the
/// file), and the tone mapping still runs only with HDR (`LARP_HDR=1`). A
/// file that is not there or not read: nothing (the load says why).
pub fn early_hdr(path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let file = file::File::parse(&text);
    let mut given = Vec::new();
    for def in SETTINGS.iter().filter(|d| matches!(d.target, Target::HdrTonemap { .. })) {
        if def.at_launch() || env(def).is_some() {
            continue;
        }
        let Some(value) = file.entries().filter(|e| e.key == def.key).last().map(|e| e.value) else {
            continue;
        };
        let Some(Some(i)) = parse(def, value) else {
            continue;
        };
        ours(def.target, Some(def.choices[i].value));
        given.push(format!("{}={}", def.key, def.choices[i].text));
    }
    if !given.is_empty() {
        tracing::info!(
            file = %path.display(),
            options = %given.join(", "),
            "settings: the HDR tone mapping's options read ahead of the replacement shaders' folder"
        );
    }
}

/// Reads the settings file at `path`, writing it with its defaults first
/// if there is none, and says in the log what it changes. Call before the
/// title runs.
pub fn load(path: PathBuf) {
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let text = file::default_text();
            match save(&path, &text) {
                Ok(()) => println!(
                    "settings       {} written with its defaults",
                    path.display()
                ),
                Err(e) => tracing::warn!(
                    "settings: {} not written ({e}), the defaults are used",
                    path.display()
                ),
            }
            text
        }
        Err(e) => {
            tracing::warn!(
                "settings: {} not read ({e}), the defaults are used",
                path.display()
            );
            String::new()
        }
    };
    let file = file::File::parse(&text);
    let mut opts: Vec<Opt> = SETTINGS
        .iter()
        .map(|def| resolution::setting(def, file.entries().filter(|e| e.key == def.key).last().map(|e| e.value)))
        .map(unlocked)
        .map(|def| Opt {
            def,
            wanted: None,
            running: None,
            queued: None,
            title: None,
            env: env(def),
        })
        .collect();
    for line in file.strays() {
        tracing::warn!(
            "settings: {} line {line}: not a `key = value` line, ignored",
            path.display()
        );
    }
    for e in file.entries() {
        if e.key == OWNED_ADDONS_KEY {
            let _ = OWNED_ADDONS.set(e.value.to_owned());
            continue;
        }
        let Some(o) = opts.iter_mut().find(|o| o.def.key == e.key) else {
            tracing::warn!(
                "settings: {} line {}: unknown key `{}`, ignored",
                path.display(),
                e.line,
                e.key
            );
            continue;
        };
        if o.def.at_launch() {
            // Not read from the file; `default` there asks for nothing.
            if !e.value.eq_ignore_ascii_case("default") {
                tracing::warn!(
                    "settings: {} line {}: {} is given at the launch ({}), not in this file; ignored",
                    path.display(),
                    e.line,
                    e.key,
                    o.def.env.unwrap_or_default()
                );
            }
            continue;
        }
        match parse(o.def, e.value) {
            Some(pick) => o.wanted = pick,
            None => larp_core::sense::fixed(
                e.key,
                e.value,
                &format!("line {} of {}: not one of {}", e.line, path.display(), file::values(o.def)),
                "default",
            ),
        }
    }
    themes_from_the_environment(&mut opts);
    for o in &mut opts {
        // The frame-rate cap set in the file (F10, the launcher) wins over `LARP_FRAME_RATE`
        // (a launcher's or script's), which holds only while the file says default.
        if o.def.key == "frame_rate"
            && o.wanted.is_some()
            && let Some((text, _)) = o.env.take()
        {
            println!("frame rate     the settings file's cap wins over LARP_FRAME_RATE={text}");
        }
        o.running = o.wanted;
        // The output size at default is auto, its first choice.
        if matches!(o.def.target, Target::OutputSize { .. }) {
            o.running = o.running.or(Some(0));
        }
    }
    cohere(&mut opts, false);
    // Reflex last: its default follows frame generation (see `ours`).
    let (reflex, rest): (Vec<_>, Vec<_>) = opts.iter().partition(|o| matches!(o.def.target, Target::Reflex));
    for o in rest.into_iter().chain(reflex) {
        ours(o.def.target, o.written());
    }
    let set: Vec<String> = opts
        .iter()
        .filter(|o| o.wanted.is_some())
        .map(|o| format!("{}={}", o.def.key, o.text(o.wanted)))
        .collect();
    let fixed: Vec<String> = opts
        .iter()
        .filter(|o| !matches!(o.def.target, Target::OutputSize { .. }))
        .filter_map(|o| {
            o.env
                .as_ref()
                .map(|(t, _)| format!("{}={t} ({})", o.def.key, o.def.env.unwrap_or_default()))
        })
        .collect();
    println!(
        "settings       {}: {}{}",
        path.display(),
        if set.is_empty() {
            "every option at default (the title's own values)".to_owned()
        } else {
            format!(
                "{} of {} options set: {}",
                set.len(),
                opts.iter().filter(|o| !o.def.at_launch()).count(),
                set.join(", ")
            )
        },
        if fixed.is_empty() {
            String::new()
        } else {
            format!("; fixed by the environment: {}", fixed.join(", "))
        }
    );
    for o in opts.iter().filter(|o| matches!(o.def.target, Target::OutputSize { .. })) {
        let (given, from) = match (&o.env, o.wanted) {
            (Some((text, _)), _) => (text.clone(), o.def.env.unwrap_or_default().to_owned()),
            (None, Some(i)) => (
                file.entries().filter(|e| e.key == o.def.key).last().map_or(o.def.choices[i].text, |e| e.value).to_owned(),
                path.display().to_string(),
            ),
            (None, None) => ("auto".to_owned(), "the default".to_owned()),
        };
        resolution::report(&given, &from, o.written().map(size_of));
    }
    println!("settings       {}", marked_line(&opts, larp_gpu::console::current().name()));
    fingerprint(&opts);
    *state() = Some(State {
        path,
        file,
        opts,
        menu: menu::Menu::default(),
        manager: None,
        live: false,
        applied: false,
        // After the replacement shaders' folder was read (`run.rs`): whether it took the tone mapping's.
        hdr: coherent::Hdr::of_run(),
    });
    script::start();
}

/// The variables that give the in-game panels' theme at the start (the launcher's Theme and Accent colour
/// rows, 1.4), by settings.ini's key. Unlike an option's own variable ([`env`]) they fix nothing: F10's
/// Menu theme and Menu accent rows still change the theme, and save it to the file.
const THEME_VARIABLES: [(&str, &str); 2] = [("ui_theme", "LARP_THEME"), ("ui_accent", "LARP_ACCENT")];

/// [`THEME_VARIABLES`] over the file's values: a variable set to one of its option's values (`light`, `blue`)
/// is where the run starts; any other text is said and left alone.
fn themes_from_the_environment(opts: &mut [Opt]) {
    for (key, var) in THEME_VARIABLES {
        let Ok(text) = std::env::var(var) else { continue };
        let Some(o) = opts.iter_mut().find(|o| o.def.key == key) else { continue };
        match theme_pick(o.def, &text) {
            Some(pick) => o.wanted = pick,
            None => larp_core::sense::fixed(var, &text, &format!("not one of {}", file::values(o.def)), "settings.ini's"),
        }
    }
}

/// `text` (a variable's) as a pick of `def`: one of its values by name, case and spaces aside, or `default`.
fn theme_pick(def: &Setting, text: &str) -> Option<Pick> {
    let t = text.trim();
    if t.eq_ignore_ascii_case("default") {
        return Some(None);
    }
    def.choices.iter().position(|c| c.text.eq_ignore_ascii_case(t)).map(Some)
}

#[cfg(test)]
#[test]
fn the_theme_variables_name_the_overlays_themes_and_fix_nothing() {
    use larp_gpu::overlay::theme::{ACCENTS, THEMES};
    let def = |key: &str| SETTINGS.iter().find(|s| s.key == key).unwrap();
    let (theme, accent) = (def("ui_theme"), def("ui_accent"));
    // The same names and order as the overlay's (and the launcher's rows).
    assert_eq!(theme.choices.iter().map(|c| c.text).collect::<Vec<_>>(), THEMES.map(|t| t.name()));
    assert_eq!(accent.choices.iter().map(|c| c.text).collect::<Vec<_>>(), ACCENTS.map(|a| a.name()));
    assert!(theme.choices.iter().enumerate().all(|(i, c)| c.value == i as f64));
    assert!(accent.choices.iter().enumerate().all(|(i, c)| c.value == i as f64));
    // No variable of their own: F10 shows the rows and changes them whatever the launcher gave.
    assert_eq!((theme.env, accent.env, theme.when, accent.when), (None, None, When::Now, When::Now));
    assert!(!theme.experimental() && !accent.experimental() && !theme.at_launch());
    assert_eq!(theme_pick(theme, " Light "), Some(Some(1)));
    assert_eq!(theme_pick(theme, "OLED"), Some(Some(3)));
    assert_eq!(theme_pick(theme, "default"), Some(None));
    assert_eq!(theme_pick(theme, "sepia"), None);
    assert_eq!(theme_pick(accent, "pink"), Some(Some(5)));
    assert_eq!(THEME_VARIABLES.map(|(k, _)| k), ["ui_theme", "ui_accent"]);
}

/// `def` as this run offers it: in a developer's run (`LARP_DEV=1`, `larp_core::sense::locked`) with
/// every value the title takes ([`whole`]), so settings.ini and F10 can ask for the values a player's
/// run holds back (sun and lamp shadows above Low, 1.3.1 as in 1.3 RC4; the ray-tracing structures too until 1.4);
/// else as it is, where settings.ini's other values make no sense and run the default.
fn unlocked(def: &'static Setting) -> &'static Setting {
    if larp_core::sense::locked(def.key) { def } else { whole(def) }
}

/// `def` with the title's whole list ([`Setting::all_choices`]).
fn whole(def: &'static Setting) -> &'static Setting {
    static TABLE: std::sync::OnceLock<Vec<Setting>> = std::sync::OnceLock::new();
    if def.all_choices() == def.choices {
        return def;
    }
    let table = TABLE.get_or_init(|| SETTINGS.iter().map(|s| Setting { choices: s.all_choices(), ..*s }).collect());
    table.iter().find(|s| s.key == def.key).unwrap_or(def)
}

/// The session's line of the values no console runs by default (`larp_game::settings::mark`), for bug
/// reports: larp's own defaults put in over the console's (`ConsoleDefault::larp`, where left at default),
/// and each setting with console defaults whose value this run writes (settings.ini's, the environment's)
/// that is marked, with its mark; one left at default is never marked.
fn marked_line(opts: &[Opt], console: &str) -> String {
    let ours: Vec<String> = opts
        .iter()
        .filter(|o| o.written().is_none())
        .filter_map(|o| Some(format!("{}={}", o.def.key, o.number(larp_game::settings::console_default(o.def.key)?.larp?))))
        .collect();
    let marked: Vec<String> = opts
        .iter()
        .filter_map(|o| {
            let v = o.written()?;
            let m = larp_game::settings::mark(o.def.key, v)?;
            let why = match m {
                Mark::NonConsole => m.short().to_owned(),
                Mark::Known(_) => m.long(),
            };
            Some(format!("{}={} ({why})", o.def.key, o.number(v)))
        })
        .collect();
    format!(
        "console defaults of {console}; larp's defaults: {}; values neither console runs: {}",
        if ours.is_empty() { "none".to_owned() } else { ours.join(", ") },
        if marked.is_empty() { "none".to_owned() } else { marked.join(", ") }
    )
}

/// A short mark of the values in effect (the file's or the environment's), which the heartbeat line names
/// (`larp_gpu::heartbeat`); said when it changes, so a heartbeat's mark leads back to the settings lines above it.
fn fingerprint(opts: &[Opt]) {
    let text: String = opts.iter().map(|o| format!("{}={:?};", o.def.key, o.written())).collect();
    let mark = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)) as u32;
    if larp_gpu::heartbeat::set_settings(mark) {
        println!("settings       fingerprint {mark:08x}");
    }
}

/// The settings file's choice for `key` this run (its text), for what reads
/// an option at the start (the pads); `None` at default, with the
/// environment's variable set (the reader takes it), or before [`load`].
pub fn chosen(key: &str) -> Option<&'static str> {
    let guard = state();
    let o = guard.as_ref()?.opts.iter().find(|o| o.def.key == key)?;
    if o.env.is_some() {
        return None;
    }
    o.running.map(|i| o.def.choices[i].text)
}

/// settings.ini's `owned_addons`: the store ids of add-ons the user owns, as
/// text (no list of choices; `modules::xstore` reads it once, at the start,
/// after `LARP_OWNED_DURABLES`, `LARP_OWNED` and `VICTORY_OWNED_DURABLES`).
const OWNED_ADDONS_KEY: &str = "owned_addons";
static OWNED_ADDONS: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The file's `owned_addons`, if it has one (known from [`load`] on).
pub fn owned_addons() -> Option<&'static str> {
    OWNED_ADDONS.get().map(String::as_str)
}

/// The output size this run asks for: the environment's, else the file's, else
/// auto ([`resolution`]). Known from [`load`] on (`None` before it).
pub fn output_size() -> Option<(u32, u32)> {
    let guard = state();
    let s = guard.as_ref()?;
    let o = s.opts.iter().find(|o| matches!(o.def.target, Target::OutputSize { .. }))?;
    o.written().map(size_of)
}

/// The title's settings manager is hooked: its apply always, its update's
/// condition if `live` (else every change waits for the next start).
pub fn hooked(manager: &'static SettingsManager, live: bool) {
    LIVE.store(live, Ordering::Relaxed);
    if let Some(s) = state().as_mut() {
        s.manager = Some(manager);
        s.live = live;
    }
    #[cfg(feature = "diagnostics")]
    if live {
        let _ = count::TABLE.set(manager);
        larp_gpu::on_report(count::report);
    }
}

/// Whether the title's update's condition is hooked: a change made while the title runs takes
/// effect at once, and [`asking`] (with the LOD scale's hold in it) runs every frame.
pub fn live() -> bool {
    LIVE.load(Ordering::Relaxed)
}

/// Where the title keeps its world LOD scale, in the image (`larp_game::hooks::LodScale`).
pub fn lod_scale_at(at: usize) {
    LOD_SCALE_AT.store(at, Ordering::Relaxed);
}

/// The value the `lod_scale` option asks this run for, `None` for the title's own (`0` = nothing
/// asked).
fn lod_want(want: Option<f64>) {
    LOD_WANT.store(want.map_or(0, |v| (v as f32).to_bits()), Ordering::Relaxed);
}

/// One look at the title's world LOD scale and its correction: the value found before the
/// write, when it wrote. Nothing is touched while nothing is asked for, and an equal value is not
/// written again.
fn lod_hold(want: u32, at: usize) -> Option<u32> {
    if want == 0 || at == 0 {
        return None;
    }
    // SAFETY: the global the table names, in the image at `at` (the caller stored the table's
    // RVA plus the base, before the title ran): a f32, read and written here as the u32 the
    // title's own store makes it.
    let was = unsafe { (at as *const u32).read_volatile() };
    if was == want {
        return None;
    }
    // SAFETY: as above; the same width and alignment the title stores it with.
    unsafe { (at as *mut u32).write_volatile(want) };
    Some(was)
}

/// Whether a correction may be said: sixteen lines a run, then silence.
fn lod_say(said: &AtomicU8) -> bool {
    let n = said.load(Ordering::Relaxed);
    if n >= 16 {
        return false;
    }
    said.store(n + 1, Ordering::Relaxed);
    true
}

/// One hold of the title's world LOD scale: what the `lod_scale` option asked for is put back
/// whenever the title has replaced it. Called at the entry of the settings manager update's
/// condition (every frame in the world), or from a thread's loop when that is not watched.
pub fn lod_scale_once() {
    let want = LOD_WANT.load(Ordering::Relaxed);
    let Some(was) = lod_hold(want, LOD_SCALE_AT.load(Ordering::Relaxed)) else {
        return;
    };
    if lod_say(&LOD_SAID) {
        tracing::info!(
            "settings: object detail distance put back to {} (the title's LOD start-up stored {})",
            f32::from_bits(want),
            f32::from_bits(was)
        );
    }
}

/// Diagnostics: what the hooks of the manager's update and of its condition
/// saw since the last report, so a run's log says whether a change made in
/// the menu was given, held by a flag of the manager ([`asking`] gives
/// nothing while either is set), and committed by an update.
#[cfg(feature = "diagnostics")]
mod count {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    use larp_game::hooks::SettingsManager;

    /// The manager's offsets, read at every entry without the state's lock.
    pub(super) static TABLE: OnceLock<&'static SettingsManager> = OnceLock::new();
    /// Updates entered, and times the update's condition was asked.
    static CALLS: AtomicU64 = AtomicU64::new(0);
    static ASKED: AtomicU64 = AtomicU64::new(0);
    /// Of them, with the pending flag set and with the restart flag set at
    /// entry, whether or not a change of ours waited.
    static PENDING: AtomicU64 = AtomicU64::new(0);
    static RESTART: AtomicU64 = AtomicU64::new(0);
    /// Of them, with a change of ours waiting, and of those held by a flag.
    static WAITING: AtomicU64 = AtomicU64::new(0);
    static HELD: AtomicU64 = AtomicU64::new(0);
    /// Sets of ours given, and of those the title took as no change.
    static GIVEN: AtomicU64 = AtomicU64::new(0);
    static UNCHANGED: AtomicU64 = AtomicU64::new(0);

    /// At the update's entry.
    ///
    /// # Safety
    /// As [`super::updating`].
    pub(super) unsafe fn entered(manager: usize) {
        CALLS.fetch_add(1, Relaxed);
        let Some(m) = TABLE.get() else { return };
        // SAFETY: the manager's flag bytes (the caller; offsets of the table).
        let (pending, restart) = unsafe {
            (
                ((manager + m.pending_flag_at) as *const u8).read() != 0,
                ((manager + m.restart_flag_at) as *const u8).read() != 0,
            )
        };
        PENDING.fetch_add(u64::from(pending), Relaxed);
        RESTART.fetch_add(u64::from(restart), Relaxed);
    }

    pub(super) fn asked() {
        ASKED.fetch_add(1, Relaxed);
    }

    pub(super) fn waiting() {
        WAITING.fetch_add(1, Relaxed);
    }

    pub(super) fn held() {
        HELD.fetch_add(1, Relaxed);
    }

    pub(super) fn given(changed: bool) {
        GIVEN.fetch_add(1, Relaxed);
        UNCHANGED.fetch_add(u64::from(!changed), Relaxed);
    }

    /// The report's line: when the update ran or a change of ours waits.
    pub(super) fn report() {
        let take = |c: &AtomicU64| c.swap(0, Relaxed);
        let (calls, asked) = (take(&CALLS), take(&ASKED));
        let (pending, restart) = (take(&PENDING), take(&RESTART));
        let (waiting, held) = (take(&WAITING), take(&HELD));
        let (given, unchanged) = (take(&GIVEN), take(&UNCHANGED));
        let queued = super::QUEUED.load(Relaxed);
        if calls == 0 && given == 0 && !queued {
            return;
        }
        tracing::debug!(
            "settings manager's update since the last report: {calls} calls, at entry the pending flag set in \
             {pending} and the restart flag in {restart}; its condition asked {asked} times, {waiting} with a \
             change of ours waiting, {held} of them held by a flag; {given} sets given ({unchanged} taken as no \
             change); a change of ours waiting now: {}",
            if queued { "yes" } else { "no" }
        );
    }
}

/// Reads a field of a settings block.
///
/// # Safety
/// `block` must be a settings block of [`BLOCK_SIZE`] bytes.
unsafe fn read(block: *const u8, at: usize, kind: Kind) -> f64 {
    // SAFETY: inside the block, by the caller and the table.
    unsafe {
        let p = block.add(at);
        match kind {
            Kind::Bool => f64::from(p.read()),
            Kind::U32 => f64::from(p.cast::<u32>().read_unaligned()),
            Kind::I32 => f64::from(p.cast::<i32>().read_unaligned()),
            Kind::F32 => f64::from(p.cast::<f32>().read_unaligned()),
        }
    }
}

/// Writes a field of a settings block.
///
/// # Safety
/// As [`read`], and the block writable.
unsafe fn write(block: *mut u8, at: usize, kind: Kind, v: f64) {
    // SAFETY: inside the block, by the caller and the table.
    unsafe {
        let p = block.add(at);
        match kind {
            Kind::Bool => p.write(u8::from(v != 0.0)),
            Kind::U32 => p.cast::<u32>().write_unaligned(v as u32),
            Kind::I32 => p.cast::<i32>().write_unaligned(v as i32),
            Kind::F32 => p.cast::<f32>().write_unaligned(v as f32),
        }
    }
}

/// The value an option has in a settings block; `None` for one of the
/// layer's own options.
///
/// # Safety
/// As [`read`].
unsafe fn get(block: *const u8, target: Target) -> Option<f64> {
    // SAFETY: the caller's block; the offsets lie inside it (the table).
    unsafe {
        match target {
            Target::Field { at, kind } => Some(read(block, at, kind)),
            Target::OutputSize { width_at, height_at } => Some(size(
                read(block, width_at, Kind::U32) as u32,
                read(block, height_at, Kind::U32) as u32,
            )),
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
            | Target::RtTuning(_) => None,
        }
    }
}

/// Puts an option's value into a settings block; nothing for one of the
/// layer's own options.
///
/// # Safety
/// As [`write`].
unsafe fn put(block: *mut u8, target: Target, v: f64) {
    // SAFETY: the caller's block; the offsets lie inside it (the table).
    unsafe {
        match target {
            Target::Field { at, kind } => write(block, at, kind, v),
            Target::OutputSize { width_at, height_at } => {
                let (w, h) = size_of(v);
                write(block, width_at, Kind::U32, f64::from(w));
                write(block, height_at, Kind::U32, f64::from(h));
            }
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
            | Target::RtTuning(_) => {}
        }
    }
}

/// [`put`], and whether the block changed: a value it holds already (as the field's kind stores
/// it) is no change, given to the title as none, so it asks for no frame reset ([`asking`]).
///
/// # Safety
/// As [`put`].
unsafe fn put_changed(block: *mut u8, target: Target, v: f64) -> bool {
    // SAFETY: the caller's block, as `put` and `get` ask.
    unsafe {
        let was = get(block, target);
        put(block, target, v);
        get(block, target) != was
    }
}

/// A tone mapper chosen in the file reaches `larp_gpu::tonemap` before the
/// replacement shaders' folder is read (issue #257: it came only with the
/// whole file's load, after the folder).
#[cfg(test)]
#[test]
fn the_file_tone_mapper_is_read_ahead_of_the_shaders() {
    if std::env::var_os("LARP_HDR_TONEMAP").is_some() {
        return;
    }
    let dir = std::env::temp_dir().join(format!("larp-early-hdr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.ini");
    std::fs::write(&path, "hdr_tonemap = aces\n").unwrap();
    early_hdr(&path);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(larp_gpu::tonemap::asked_in_file());
}

#[cfg(test)]
#[test]
fn a_value_the_block_holds_already_is_no_change() {
    let mut copy = vec![0u128; BLOCK_SIZE.div_ceil(16)];
    let block = copy.as_mut_ptr().cast::<u8>();
    let taa = Target::Field { at: 0x4CC, kind: Kind::I32 };
    let blur = Target::Field { at: 0x56C, kind: Kind::Bool };
    let scale = Target::Field { at: 0x574, kind: Kind::F32 };
    // SAFETY: our block, BLOCK_SIZE bytes; the offsets are the table's.
    unsafe {
        assert!(put_changed(block, taa, 1.0));
        assert!(!put_changed(block, taa, 1.0), "the same again");
        assert!(put_changed(block, taa, 2.0));
        assert!(!put_changed(block, blur, 0.0), "the block's own false");
        assert!(put_changed(block, blur, 1.0));
        assert!(put_changed(block, scale, 0.5));
        assert!(!put_changed(block, scale, 0.5));
        // One of the layer's own options is never in the block.
        assert!(!put_changed(block, Target::UpscalerScale, 0.77));
    }
}

/// At the entry of `frame_settings_mgr_apply(manager, block, flag)`: our
/// values into `block`, which the title is about to make current; the
/// title's own values read from it first where ours are not in it.
///
/// # Safety
/// `block` must be the title's settings block, [`BLOCK_SIZE`] bytes,
/// writable, and not read by another thread meanwhile.
pub unsafe fn applying(block: *mut u8) {
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let first = !s.applied;
    s.applied = true;
    let mut ours = Vec::new();
    // The title's own changes (its settings pages) to options the file leaves at default.
    let mut changed = Vec::new();
    let taa_off = bypass_game_taa() && larp_gpu::dlss::external_active();
    let uncapped = larp_gpu::framecap::uncapped();
    for o in &mut s.opts {
        if o.def.key == "lod_scale" {
            lod_want(o.written());
        }
        // SAFETY: the caller's block.
        let Some(was) = (unsafe { get(block, o.def.target) }) else {
            continue;
        };
        if first {
            console_check(o.def.key, was);
        }
        let floored = paced(o.def.key, uncapped, floor(o.def.key, bypass_taa(o.def.key, o.written(), was, taa_off), was));
        // The cap above 60 reaches the layer's clock; at default (0) the title's interval runs.
        if o.def.key == "frame_rate" {
            larp_gpu::frame::ask_frame_rate(floored.map_or(0, |v| v as u32));
        }
        match floored {
            None => {
                if let Some(before) = o.title.filter(|&t| !first && t != was) {
                    changed.push(format!("{} {} -> {}", o.def.key, o.number(before), o.number(was)));
                }
                o.title = Some(was);
            }
            Some(v) => {
                if first {
                    o.title = Some(was);
                }
                // SAFETY: as above, and writable (the caller).
                unsafe { put(block, o.def.target, v) };
                if first {
                    ours.push(format!(
                        "{} {} (the title's {})",
                        o.def.key,
                        o.number(v),
                        o.number(was)
                    ));
                }
                if first && o.def.key == "frame_rate" && uncapped {
                    println!(
                        "frame rate     {} pacing: no frame-rate cap (the title's put at {}); frame_rate applies with frame_pacing = cap",
                        if larp_gpu::framecap::pacing() == larp_gpu::framecap::Pacing::Smooth { "smooth" } else { "off" },
                        larp_gpu::framecap::UNCAPPED_FPS
                    );
                } else if o.def.env == Some("LARP_FRAME_RATE") && o.env.is_some() && was != v && !uncapped {
                    println!(
                        "frame rate     the title's settings held a cap of {was} frames a second: made {v} (LARP_FRAME_RATE)"
                    );
                }
            }
        }
    }
    // `LARP_RATE_FLOOR`: the frame clock's least interval from the cap applied.
    if let Some(o) = s.opts.iter().find(|o| o.def.key == "frame_rate")
        // SAFETY: the caller's block.
        && let Some(fps) = unsafe { get(block, o.def.target) }
    {
        larp_gpu::frame::set_rate_floor(fps as u32);
    }
    // SAFETY: the caller's block, writable.
    unsafe { ui_layout(block, first) };
    if !changed.is_empty() {
        println!("settings       game menu: {}", changed.join(", "));
    }
    if first {
        println!(
            "settings       the title's first settings apply: {}",
            if ours.is_empty() {
                "nothing of ours in it".to_owned()
            } else {
                format!("ours put in: {}", ours.join(", "))
            }
        );
    }
}

/// What `key` is written as with frame pacing off or smooth (`uncapped`) or cap, `floored` being what
/// [`floor`] made of it: off and smooth pacing have no frame-rate cap (larp-dilih 1.4, owner: "smooth shouldn't be fps
/// limited and cap should be"), so the title's `frame_rate` is the highest it takes
/// (`larp_gpu::framecap::UNCAPPED_FPS`: its interval and its game clock's least step never hold
/// the game; the layer's clock runs at it, `larp_gpu::frame`). With `cap` the file's (F10's, the
/// launcher's, `LARP_FRAME_RATE`) cap runs as before.
fn paced(key: &str, uncapped: bool, floored: Option<f64>) -> Option<f64> {
    if key == "frame_rate" && uncapped { Some(f64::from(larp_gpu::framecap::UNCAPPED_FPS)) } else { floored }
}

#[cfg(test)]
#[test]
fn smooth_pacing_takes_the_frame_rate_cap_off() {
    // Off or smooth: no cap, whatever the file says (or default, the title's own).
    for written in [None, Some(30.0), Some(40.0), Some(60.0), Some(144.0)] {
        assert_eq!(paced("frame_rate", true, written), Some(300.0), "{written:?}");
    }
    // Cap: the file's cap, or the title's own at default.
    for written in [None, Some(30.0), Some(40.0), Some(60.0), Some(144.0)] {
        assert_eq!(paced("frame_rate", false, written), written);
    }
    // Nothing else changes.
    assert_eq!(paced("sync_interval", true, Some(2.0)), Some(2.0));
    assert_eq!(paced("desired_fps", true, None), None);
}

/// `LARP_BYPASS_GAME_TAA=1` (off by default; DelusionFix v1.6.0, from CNF's larp source of
/// 2026-12-07): read once.
fn bypass_game_taa() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_BYPASS_GAME_TAA").is_some_and(|v| v == "1"))
}

/// The title's TAA left at "default" (`written` `None`) goes off while DLSS or FSR answers in place of
/// the title's own upscaler (`upscaled`); anything else is `written` as it was.
/// shortcut: switching to the title's own upscaler in F10 mid-run leaves TAA off until the next start;
/// restore the title's value if the switch ever leaves A/B tests.
fn bypass_taa(key: &str, written: Option<f64>, title: f64, upscaled: bool) -> Option<f64> {
    if key == "taa" && upscaled && written.is_none() && title > 0.0 { Some(0.0) } else { written }
}

#[cfg(test)]
#[test]
fn taa_goes_off_only_when_left_at_default_under_an_upscaler() {
    assert_eq!(bypass_taa("taa", None, 1.0, true), Some(0.0));
    assert_eq!(bypass_taa("taa", None, 1.0, false), None);
    assert_eq!(bypass_taa("taa", Some(2.0), 1.0, true), Some(2.0)); // a chosen value stays
    assert_eq!(bypass_taa("taa", None, 0.0, true), None); // already off
    assert_eq!(bypass_taa("motion_blur", None, 1.0, true), None);
}

/// What `key` is written as: `written` (ours, or `None` to leave the title's `title`). A value
/// written in settings.ini or chosen in F10 runs as written, any of the title's whole list (the
/// settings with console defaults, `larp_game::settings::CONSOLE_DEFAULTS`, too: F10 marks the values no
/// console runs, and the session's line names them). Left at default the title's own runs, which for
/// those is the console's chosen, but for larp's own defaults (`ConsoleDefault::larp`: soft shadows Low, owner
/// 1.3 and again 1.4.1; the ray-tracing structures were Low from 1.3 to 1.3.3) and the sync interval's below.
fn floor(key: &str, written: Option<f64>, title: f64) -> Option<f64> {
    match key {
        // Sync interval left at default: 1 with variable refresh. The title's 2 is the console's 30
        // at 60 Hz; the layer presents without waiting for the refresh there, so 2 only halves the
        // title's own rate (cuddlyblanket/larp-frontier fe826c2). `LARP_NO_TEARING=1` keeps the title's.
        "sync_interval" if written.is_none() && title > 1.0 && larp_gpu::variable_refresh() => Some(1.0),
        // larp's default in place of the console's, left at default only.
        _ if written.is_none() => larp_game::settings::console_default(key).and_then(|d| d.over(title)),
        _ => written,
    }
}

/// At the title's first settings apply: whether its own value `title` of `key` is the one
/// `larp_game::settings::CONSOLE_DEFAULTS` has for the console this run is told it is; a warning once
/// where not (F10's marks would be off: the table needs the title's value). `title` is read before
/// anything of larp's is put in, and is checked against the title's columns, so larp's own defaults
/// (`ConsoleDefault::larp`) never warn.
fn console_check(key: &str, title: f64) {
    let console = larp_gpu::console::current();
    if let Some(want) = console_differs(key, title, console == larp_gpu::console::Console::SeriesS) {
        tracing::warn!(
            "settings: the title's own {key} on {} is {title}, not {want} as larp's console defaults have it; F10's marks of it may be off",
            console.name()
        );
    }
}

/// The table's value of `key` for the console (`series_s`) where the title's own `title` is another.
fn console_differs(key: &str, title: f64, series_s: bool) -> Option<f64> {
    let want = larp_game::settings::console_default(key)?.on(series_s);
    ((want - title).abs() > 1e-4).then_some(want)
}

#[cfg(test)]
mod floor_tests {
    use super::floor;
    use larp_game::settings::{CONSOLE_DEFAULTS, SETTINGS, Setting};

    /// `key`'s option as a player's run has it (sun and lamp shadows Low only).
    fn player(key: &str) -> &'static Setting {
        SETTINGS.iter().find(|d| d.key == key).unwrap()
    }

    /// `key`'s option with the title's whole list, as a developer's run has it.
    fn def(key: &str) -> &'static Setting {
        super::whole(player(key))
    }

    /// An option as a run holds it: `wanted` from the file (a choice's text), the title's own `title`.
    fn opt(key: &str, wanted: Option<&str>, title: Option<f64>) -> super::Opt {
        let def = def(key);
        let pick = wanted.map(|t| def.choices.iter().position(|c| c.text == t).unwrap());
        super::Opt { def, wanted: pick, running: pick, queued: None, title, env: None }
    }

    /// `floor` with the developer override (`LARP_DEV=1`) on or off, on this test's thread alone.
    fn floor_dev(dev: bool, key: &str, written: Option<f64>, title: f64) -> Option<f64> {
        larp_core::sense::dev_for_this_thread(Some(dev));
        let runs = floor(key, written, title);
        larp_core::sense::dev_for_this_thread(None);
        runs
    }

    #[test]
    fn a_written_value_runs_as_written_in_a_players_run_and_a_developers() {
        // No lock: every value of the title's list, over every title value, with or without LARP_DEV=1.
        for d in CONSOLE_DEFAULTS {
            let values: Vec<f64> = def(d.key).choices.iter().map(|c| c.value).collect();
            for &title in &values {
                for &w in &values {
                    assert_eq!(floor_dev(false, d.key, Some(w), title), Some(w), "{} {w} over the title's {title}", d.key);
                    assert_eq!(floor_dev(true, d.key, Some(w), title), Some(w), "{} {w} over the title's {title} (dev)", d.key);
                }
            }
        }
    }

    #[test]
    fn left_at_default_the_consoles_own_runs() {
        // The title's own value is the console's (its device type): nothing of ours is put in, in either run,
        // but larp's own default where it has one.
        for d in CONSOLE_DEFAULTS {
            for console in [d.series_s, d.series_x] {
                let want = d.larp.filter(|l| *l != console);
                assert_eq!(floor_dev(false, d.key, None, console), want, "{}", d.key);
                assert_eq!(floor_dev(true, d.key, None, console), want, "{}", d.key);
            }
        }
        // GI's Ultra is the title's again; soft shadows run at larp's Low (owner, 1.3 and 1.4.1); the structures run
        // the console's own since 1.4 (owner 12-12: "use high bvh default").
        assert_eq!(floor("global_illumination_quality", None, 3.0), None);
        assert_eq!(floor("bvh_quality", None, 2.0), None, "Series X's own High");
        assert_eq!(floor("bvh_quality", None, 0.0), None, "Series S's own Low");
        assert_eq!(floor("shadow_soft_shadows", None, 2.0), Some(0.0), "the consoles' High: larp's Low");
        assert_eq!(floor("shadow_soft_shadows", Some(2.0), 0.0), Some(2.0), "High chosen: kept");
        assert_eq!(floor("bvh_quality", Some(2.0), 0.0), Some(2.0), "High chosen: kept");
    }

    #[test]
    fn a_chosen_sync_interval_stays() {
        // (Left at default with the title's 2 it is 1 on a screen of variable refresh.)
        assert_eq!(floor("sync_interval", Some(2.0), 2.0), Some(2.0));
        assert_eq!(floor("sync_interval", Some(1.0), 2.0), Some(1.0));
        assert_eq!(floor("sync_interval", None, 1.0), None);
    }

    #[test]
    fn settings_ini_takes_the_titles_whole_list_but_low_alone_for_two_in_a_players_run() {
        larp_core::sense::dev_for_this_thread(Some(false));
        let value = |key: &str, text: &str| {
            let d = super::unlocked(player(key));
            super::parse(d, text).map(|p| p.map(|i| d.choices[i].value))
        };
        // 1.3.1, as in 1.3 RC4: sun and lamp shadows take default and low alone (the ray-tracing structures
        // too until 1.4).
        for key in ["rt_directional_shadows", "rt_local_shadows"] {
            assert_eq!(value(key, "low"), Some(Some(0.0)), "{key}");
            assert_eq!(value(key, "default"), Some(None), "{key}");
            for text in ["medium", "high", "ultra", "1", "2"] {
                assert_eq!(value(key, text), None, "{key} {text}");
            }
            assert_eq!(super::file::values(super::unlocked(player(key))), "default, low", "{key}");
        }
        // The others: the title's whole list (the structures' tier 4 included since 1.4).
        assert_eq!(value("bvh_quality", "ultra+"), Some(Some(4.0)));
        assert_eq!(value("bvh_quality", "high"), Some(Some(2.0)));
        assert_eq!(value("shadow_soft_shadows", "medium"), Some(Some(1.0)));
        assert_eq!(value("global_illumination_quality", "ultra"), Some(Some(3.0)));
        assert_eq!(value("rt_dynamic_shadows", "off"), Some(Some(0.0)));
        assert_eq!(value("rt_lod_light_shadows", "on"), Some(Some(1.0)));
        assert_eq!(value("rt_lod_light_shadows", "default"), Some(None));
        assert_eq!(value("rt_local_shadows", "extreme"), None);
        larp_core::sense::dev_for_this_thread(None);
    }

    /// What `load` makes of settings.ini's `text` for `key` in a player's run (`dev` false) or a
    /// developer's: the value written (`None`: default, a value refused with a line too), and what runs
    /// over the title's own `title`.
    fn from_file(dev: bool, key: &str, text: &str, title: f64) -> (Option<f64>, Option<f64>) {
        larp_core::sense::dev_for_this_thread(Some(dev));
        let file = super::file::File::parse(&format!("[picture]\n{key} = {text}\n"));
        let d = super::unlocked(player(key));
        let e = file.entries().find(|e| e.key == key).unwrap();
        // `load`: a value that is not a choice makes no sense and leaves the option at default.
        let written = super::parse(d, e.value).flatten().map(|i| d.choices[i].value);
        let runs = floor(key, written, title);
        larp_core::sense::dev_for_this_thread(None);
        (written, runs)
    }

    #[test]
    fn an_older_files_medium_ray_tracing_is_refused_in_a_players_run_and_runs_the_default() {
        // Files of older builds often hold medium for these (1.3 took it: about 12% fps on the bench).
        // Series X's own values: structures High, sun and lamp shadows Low. The structures take any value
        // since 1.4 (owner 12-12).
        assert_eq!(from_file(false, "bvh_quality", "medium", 2.0), (Some(1.0), Some(1.0)), "taken as written");
        assert_eq!(from_file(false, "bvh_quality", "default", 2.0), (None, None), "the console's own High");
        assert_eq!(from_file(false, "rt_directional_shadows", "medium", 0.0), (None, None), "the console's own Low");
        assert_eq!(from_file(false, "rt_local_shadows", "medium", 0.0), (None, None), "the console's own Low");
        assert_eq!(from_file(false, "rt_local_shadows", "MEDIUM", 0.0), (None, None));
        // Low as written stays.
        assert_eq!(from_file(false, "rt_local_shadows", "low", 0.0), (Some(0.0), Some(0.0)));
    }

    #[test]
    fn a_developers_run_takes_medium_ray_tracing_from_settings_ini() {
        for (key, title) in [("bvh_quality", 2.0), ("rt_directional_shadows", 0.0), ("rt_local_shadows", 0.0)] {
            assert_eq!(from_file(true, key, "medium", title), (Some(1.0), Some(1.0)), "{key}");
        }
        assert_eq!(from_file(true, "bvh_quality", "ultra+", 2.0), (Some(4.0), Some(4.0)));
    }

    #[test]
    fn an_older_files_values_stay_where_set_and_default_goes_back_to_the_console() {
        // Files of 1.3 RC1 to RC4.1: the launcher's presets wrote sun and lamp shadows Low, its Auto wrote
        // `default`; the forced values (soft shadows and structures Low, GI High) were never written.
        let file = super::file::File::parse(
            "[picture]\nframe_rate = 60\n\n[untested]\nrt_directional_shadows = low\nrt_local_shadows = low\nbvh_quality = default\nshadow_soft_shadows = default\n",
        );
        let read = |key: &str| {
            let text = file.entries().filter(|e| e.key == key).last().map_or("default", |e| e.value);
            super::parse(def(key), text).unwrap().map(|i| def(key).choices[i].value)
        };
        // Set: kept, as written (Low runs over a title's High too).
        assert_eq!(floor("rt_directional_shadows", read("rt_directional_shadows"), 2.0), Some(0.0));
        assert_eq!(floor("rt_local_shadows", read("rt_local_shadows"), 0.0), Some(0.0));
        // `default` or not there: the default again (the console's own structures since 1.4, larp's Low soft
        // shadows, the console's Medium GI).
        assert_eq!(floor("bvh_quality", read("bvh_quality"), 2.0), None);
        assert_eq!(floor("shadow_soft_shadows", read("shadow_soft_shadows"), 2.0), Some(0.0));
        assert_eq!(floor("global_illumination_quality", read("global_illumination_quality"), 1.0), None);
    }

    #[test]
    fn f10_shows_the_mark_beside_a_value_no_console_runs() {
        // A value of either console's: as before.
        // (The structures: the consoles' defaults differ, so each console's is tagged.)
        assert_eq!(opt("bvh_quality", Some("high"), None).shown(Some(2)), "high (Series X)");
        assert_eq!(opt("bvh_quality", Some("low"), None).shown(Some(0)), "low (Series S)");
        assert_eq!(opt("bvh_quality", None, Some(2.0)).shown(None), "title (high)", "default: untagged");
        assert_eq!(opt("shadow_soft_shadows", None, Some(2.0)).shown(None), "default (low)", "larp's default over the title's High");
        assert_eq!(opt("shadow_soft_shadows", None, None).shown(Some(0)), "low", "larp's default: no mark");
        assert_eq!(opt("shadow_soft_shadows", None, None).shown(Some(2)), "high", "the consoles' own: no mark");
        // Default is the console's own: never marked, whatever the title gives.
        assert_eq!(opt("rt_local_shadows", None, Some(2.0)).shown(None), "title (high)");
        // Neither console's: non-console, or the known issue.
        let local = opt("rt_local_shadows", Some("medium"), Some(0.0));
        assert_eq!(local.shown(local.wanted), "medium (known issue)");
        assert_eq!(local.text(local.wanted), "medium", "the file's and the log's text stays the choice's");
        assert_eq!(opt("bvh_quality", None, None).shown(Some(4)), "ultra+ (non-console)");
        assert_eq!(opt("global_illumination_quality", None, None).shown(Some(3)), "ultra (known issue)");
        assert_eq!(opt("rt_directional_shadows", None, None).shown(Some(1)), "medium (known issue)");
        assert_eq!(opt("rt_dynamic_shadows", None, None).shown(Some(0)), "off (non-console)");
        // Other options have no marks.
        assert_eq!(opt("water_quality", None, None).shown(Some(3)), "ultra");
    }

    #[test]
    fn the_sessions_line_names_every_value_no_console_runs() {
        let opts = vec![
            opt("rt_local_shadows", Some("medium"), None),
            opt("bvh_quality", Some("ultra+"), None),
            opt("rt_directional_shadows", Some("low"), None),
            opt("shadow_soft_shadows", None, Some(2.0)),
            opt("water_quality", Some("ultra"), None),
        ];
        assert_eq!(
            super::marked_line(&opts, "Xbox Series X"),
            "console defaults of Xbox Series X; larp's defaults: shadow_soft_shadows=low; values neither console runs: rt_local_shadows=medium (known issue #244: black 16 x 16 blocks in lamp shadows), bvh_quality=ultra+ (non-console)"
        );
        // The environment's value counts as written.
        let mut gi = opt("global_illumination_quality", None, None);
        gi.env = Some(("ultra".into(), 3.0));
        assert_eq!(
            super::marked_line(&[gi], "Xbox Series S"),
            "console defaults of Xbox Series S; larp's defaults: none; values neither console runs: global_illumination_quality=ultra (known issue PR #248: an 8 x 8 grid on cars and glass)"
        );
        // Every value at default, or a console's: none.
        let none = vec![opt("bvh_quality", Some("low"), None), opt("rt_dynamic_shadows", None, Some(1.0)), opt("shadow_soft_shadows", Some("high"), None)];
        assert_eq!(super::marked_line(&none, "Xbox Series S"), "console defaults of Xbox Series S; larp's defaults: none; values neither console runs: none");
        let both = vec![opt("bvh_quality", None, Some(2.0)), opt("shadow_soft_shadows", None, Some(2.0))];
        assert_eq!(
            super::marked_line(&both, "Xbox Series X"),
            "console defaults of Xbox Series X; larp's defaults: shadow_soft_shadows=low; values neither console runs: none"
        );
    }

    #[test]
    fn the_first_apply_checks_the_titles_own_against_the_consoles() {
        assert_eq!(super::console_differs("bvh_quality", 2.0, false), None);
        assert_eq!(super::console_differs("bvh_quality", 0.0, true), None);
        assert_eq!(super::console_differs("bvh_quality", 2.0, true), Some(0.0), "Series S's own is Low");
        assert_eq!(super::console_differs("shadow_soft_shadows", 0.0, false), Some(2.0));
        // The title's own High (read before larp's Low goes in) is no difference: larp's default never warns.
        assert_eq!(super::console_differs("shadow_soft_shadows", 2.0, false), None);
        assert_eq!(super::console_differs("water_quality", 3.0, false), None, "no console default: not checked");
    }
}

/// The output size this run's first settings apply made current: the size
/// the title makes its targets at, once (`(0, 0)` before it).
static RUN_OUTPUT: std::sync::Mutex<(u32, u32)> = std::sync::Mutex::new((0, 0));

/// Retail b99f876b: the UI plane (the video settings' `uiOverlay` +0x638 and
/// `uiResolution` +0x63C, +0x640). With it on, the title makes a second set
/// of back buffers at that size, draws its interface into it and hands both
/// planes over (`larp_gpu` planes stretches each over the window). With an
/// output other than 4K it is on at 4K, as the back-buffer pool sized for
/// that output expects (`apps/larp` hooks' `backbuffer_pool`); at 4K it is
/// off (a flag the title saved from a run at another size would otherwise
/// stay on). The size is the run's, from its
/// first apply: the title makes its back buffers once.
///
/// # Safety
/// `block` must be the title's settings block, writable.
unsafe fn ui_layout(block: *mut u8, first: bool) {
    let Some((width_at, height_at)) = SETTINGS.iter().find_map(|d| match d.target {
        Target::OutputSize { width_at, height_at } => Some((width_at, height_at)),
        _ => None,
    }) else {
        return;
    };
    let mut run = RUN_OUTPUT.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: inside the block (the table), by the caller.
    unsafe {
        if first {
            *run = (read(block, width_at, Kind::U32) as u32, read(block, height_at, Kind::U32) as u32);
            println!(
                "ui layout      output {}x{}; the title's UI plane as it came: on {}, {}x{}",
                run.0,
                run.1,
                read(block, 0x638, Kind::Bool),
                read(block, 0x63C, Kind::U32),
                read(block, 0x640, Kind::U32)
            );
            // The window's picture keeps the output's size when the UI plane is larger.
            larp_gpu::set_present_size(run.0, run.1);
        }
        match *run {
            (0, _) | (_, 0) => {}
            (3840, 2160) => write(block, 0x638, Kind::Bool, 0.0),
            _ => {
                write(block, 0x638, Kind::Bool, 1.0);
                write(block, 0x63C, Kind::U32, 3840.0);
                write(block, 0x640, Kind::U32, 2160.0);
            }
        }
    }
}

/// At the entry of `frame_settings_mgr_update(manager)`, in a diagnostics
/// build: counted.
///
/// # Safety
/// `manager` must be the title's settings manager.
#[cfg(feature = "diagnostics")]
pub unsafe fn updating(manager: usize) {
    // SAFETY: the caller's.
    unsafe { count::entered(manager) };
}

/// At the entry of `frame_settings_mgr_needs_update(manager)`: a change
/// waiting to take effect in this run goes to the manager's set in a copy
/// of its current block, unless the manager holds a pending or a
/// restart-pending block of its own (then at a later frame).
///
/// The place is the title's: the manager's update is a node of a job
/// graph the title begins every frame, and this function is the node's
/// condition. With the settings file idle and nothing pending it answers
/// no and the update is not entered, which is every frame of the world;
/// the update itself is no place to hand a change over. The condition is
/// asked every frame, after the frame before's run of the graph was waited
/// for and before this one's update can be queued, so the set races with
/// no update, and its answer then has the pending flag the set raised:
/// the update commits the change in the same frame. A change of the
/// restart list needs no update (`larp_game::settings::When::Reset`).
///
/// # Safety
/// `manager` must be the title's settings manager, at the entry of its
/// update's condition.
pub unsafe fn asking(manager: usize) {
    // (the world LOD scale's hold, before any return: [`lod_scale_once`])
    lod_scale_once();
    #[cfg(feature = "diagnostics")]
    count::asked();
    if !QUEUED.load(Ordering::Acquire) {
        return;
    }
    #[cfg(feature = "diagnostics")]
    count::waiting();
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let Some(m) = s.manager else { return };
    // SAFETY: the manager's flag bytes (the caller; offsets of the table).
    let busy = unsafe {
        ((manager + m.pending_flag_at) as *const u8).read() != 0
            || ((manager + m.restart_flag_at) as *const u8).read() != 0
    };
    if busy {
        #[cfg(feature = "diagnostics")]
        count::held();
        return;
    }
    // Aligned as the title's own blocks; a copy the title only reads.
    let mut copy = vec![0u128; BLOCK_SIZE.div_ceil(16)];
    let block = copy.as_mut_ptr().cast::<u8>();
    // SAFETY: the manager's current block, BLOCK_SIZE bytes; written only
    // on this thread (by the apply).
    unsafe {
        std::ptr::copy_nonoverlapping((manager + m.current_at) as *const u8, block, BLOCK_SIZE)
    };
    let (mut given, mut same) = (Vec::new(), Vec::new());
    let taa_off = bypass_game_taa() && larp_gpu::dlss::external_active();
    let uncapped = larp_gpu::framecap::uncapped();
    for o in &mut s.opts {
        let Some(pick) = o.queued.take() else {
            continue;
        };
        o.running = pick;
        if o.def.target.in_block()
            && let Some(v) = pick.map(|i| o.def.choices[i].value).or_else(|| o.title.map(|t| at_default(o.def.key, t, taa_off, uncapped)))
        {
            let said = format!("{}={}", o.def.key, o.number(v));
            // SAFETY: our copy, BLOCK_SIZE bytes.
            if unsafe { put_changed(block, o.def.target, v) } { given.push(said) } else { same.push(said) }
        }
    }
    QUEUED.store(false, Ordering::Release);
    drop(guard);
    if given.is_empty() {
        // What the title holds already: no set, so no frame reset for a field of its restart list.
        if !same.is_empty() {
            println!("settings       not given to the title, which holds them already: {}", same.join(", "));
        }
        return;
    }
    // SAFETY: the manager's vtable and its set slot (the table); the set
    // reads the copy (frame_settings_copy into its pending block) and does
    // not keep it.
    let changed = unsafe {
        let vtable = *(manager as *const usize);
        let set: extern "system" fn(usize, usize) -> u8 =
            std::mem::transmute(*((vtable + m.set_slot) as *const usize));
        set(manager, block as usize)
    };
    #[cfg(feature = "diagnostics")]
    count::given(changed & 1 != 0);
    println!(
        "settings       given at once to the title's settings manager ({}): {}{}",
        thread(),
        given.join(", "),
        if changed & 1 != 0 {
            ""
        } else {
            "; it took no change"
        }
    );
    drop(copy);
}

/// What a "default" pick of `key` gives the title while its own value is `title`: what [`applying`]
/// writes for an option left at default (larp's own default where it has one, the sync interval's,
/// off or smooth pacing's frame rate, TAA off under an upscaler), else the title's own. Up to 1.4 F10's
/// default gave the title's own here, so a sync interval of 2 chosen before stayed 2 until the next
/// start (issue #330).
fn at_default(key: &str, title: f64, taa_off: bool, uncapped: bool) -> f64 {
    paced(key, uncapped, floor(key, bypass_taa(key, None, title, taa_off), title)).unwrap_or(title)
}

#[cfg(test)]
#[test]
fn f10s_default_gives_larps_default_not_the_titles() {
    // larp's own defaults over the title's (the consoles' High): Low.
    assert_eq!(at_default("shadow_soft_shadows", 2.0, false, false), 0.0);
    // The structures: the console's own since 1.4 (owner 12-12: "use high bvh default").
    assert_eq!(at_default("bvh_quality", 2.0, false, false), 2.0);
    // The console's own where larp has none.
    assert_eq!(at_default("global_illumination_quality", 1.0, false, false), 1.0);
    assert_eq!(at_default("sync_interval", 1.0, false, false), 1.0);
    // TAA off under an upscaler, the title's without one.
    assert_eq!(at_default("taa", 2.0, true, false), 0.0);
    assert_eq!(at_default("taa", 2.0, false, false), 2.0);
    // Off or smooth pacing: no cap; with the cap the title's own.
    assert_eq!(at_default("frame_rate", 30.0, false, true), f64::from(larp_gpu::framecap::UNCAPPED_FPS));
    assert_eq!(at_default("frame_rate", 30.0, false, false), 30.0);
}

/// The calling thread, for the log.
fn thread() -> String {
    // SAFETY: a plain query.
    let id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    format!("thread {id}")
}

#[cfg(test)]
mod lod_tests {
    use std::sync::atomic::AtomicU8;

    use super::{lod_hold, lod_say};

    /// The hold writes only an asked value that differs, and says sixteen corrections at most.
    #[test]
    fn the_lod_scale_hold_writes_only_a_change() {
        let mut scale = 1.0f32.to_bits();
        let at = &raw mut scale as usize;
        assert_eq!(lod_hold(0, at), None, "nothing asked");
        assert_eq!(lod_hold(2.0f32.to_bits(), 0), None, "no global");
        assert_eq!(lod_hold(2.0f32.to_bits(), at), Some(1.0f32.to_bits()));
        assert_eq!(f32::from_bits(scale), 2.0);
        assert_eq!(lod_hold(2.0f32.to_bits(), at), None, "already held");
        let said = AtomicU8::new(0);
        assert_eq!((0..20).filter(|_| lod_say(&said)).count(), 16);
    }
}

/// The environment takes a total multiplier. A bare 1 historically means "on" (2x).
/// settings.ini uses the choice text, and its numeric fallback is a generated count.
fn frame_generation_env(s: &Setting, text: &str) -> Option<f64> {
    match text.trim() {
        "0" => Some(0.0),
        "1" | "2" => Some(1.0),
        "3" => Some(2.0),
        "4" => Some(3.0),
        "5" => Some(4.0),
        "6" => Some(5.0),
        t => s.choices.iter().find(|c| c.text.eq_ignore_ascii_case(t)).map(|c| c.value),
    }
}

#[cfg(test)]
#[test]
fn frame_generation_choices_and_environment_agree() {
    let s = SETTINGS.iter().find(|s| s.key == "frame_generation").unwrap();
    for (i, name) in ["off", "2x", "3x", "4x", "5x", "6x"].into_iter().enumerate() {
        let value = Some(i as f64);
        assert_eq!(parse(s, name).flatten().map(|j| s.choices[j].value), value);
        assert_eq!(frame_generation_env(s, name), value);
        let number = if i == 0 { 0 } else { i + 1 };
        assert_eq!(frame_generation_env(s, &number.to_string()), value);
    }
    assert_eq!(frame_generation_env(s, "1"), Some(1.0));
    assert_eq!(frame_generation_env(s, " 6X "), Some(5.0));
    assert_eq!(frame_generation_env(s, "7"), None);
    assert_eq!(parse(s, "7x"), None);
    assert_eq!(parse(s, "default"), Some(None));
}
