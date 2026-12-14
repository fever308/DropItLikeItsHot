# dilih-stable: settings, switches and technical reference

This is the full reference for dilih-stable (larp-dilih before 1.4): every `LARP_*` switch, how the launcher, the F10 menu and the shader
steps work inside, building from source and the tester package. It was the README up to 1.3; players should start
with the [README](../README.md). Switches go in the launcher's Advanced > Further switches box (one `NAME=value` a
line, the `LARP_` prefix optional) or in the environment of `larp.exe`. "The title" below is the game.

## Building

Requirements: Windows 10/11 x64, Rust (pinned in `rust-toolchain.toml`), a
C++17 compiler, and `dxc` (the one `DXC` names, else the newest of the Windows
Kits, else `dxc` on the path).

```powershell
cargo build --release -p larp
target\release\larp.exe run <game dir>\<the title's exe> --execute
```

Before a push, `scripts\check.ps1` runs clippy with warnings as errors (`-D warnings`) and the tests.

`scripts\get-runtime.ps1` downloads the runtime `larp.exe` loads beside itself
into `target\release`: the Agility SDK's `D3D12\` (the version `agility.rs`
names; without it the system's runtime has no buffer views by byte offset)
and `SDL3.dll` (DualShock 4 and DualSense pads), which it finds there, and
FSR into `fsr\` and DLSS into `dlss\`, which it reads from the folders
`LARP_FSR_PATH` and `LARP_DLSS_PATH` name. FSR's and DLSS's files are pinned by SHA-256.

The replacement shaders are not in the repository: they are translations of
the game's own shader programs, which [docs/asset-policy.md](asset-policy.md)
keeps out, and this repository does not distribute them or link to a copy. A build
without `LARP_SHADERS_DIR` still builds and the game still runs, but every program
a replacement would cover runs the translator's own output instead (the build
warns `no replacement shaders in ...`): the picture faults the replacements fix can
show, programs the translator refuses are not drawn, and the HDR tone-mapping
replacements are not there. With a copy of the shader folder, point the build at
the folder that holds `replace\`; the build compiles it into
`target\shader-replace`:

```powershell
$env:LARP_SHADERS_DIR = '<folder holding replace\>'
cargo build --release -p larp
```

The build also draws the program's icon, the DILIH drop mark (`apps/larp/src/icon.rs`, the shape and colours in
`crates/larp-gpu/src/overlay/logo.rs`), into `target\icon\larp.ico` and links it into `larp.exe` (MSVC targets;
no resource compiler needed). There is no image file in the repository (docs/asset-policy.md).

The release profile uses fat LTO with one codegen unit (whole-program optimisation, 1.4; `diag` and `tracy` inherit
it). A release package has two programs of one commit, built one after the other: `larp.exe` for every x86-64
processor, then `larp-avx2.exe`, the same built for x86-64-v3 (AVX2, FMA, BMI1/2, F16C, LZCNT, MOVBE) into its own
target folder (`scripts\package-testers.ps1`):

```powershell
cargo build --release -p larp --target-dir target
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release -p larp --target-dir target-v3
Copy-Item target-v3\release\larp.exe <package>\bin\larp-avx2.exe
```

It was `larp-v3.exe` in 1.4.0 (renamed: "v3" read as an older program); the launcher never starts that name and
deletes `bin\larp-v3.exe` where `bin\larp-avx2.exe` is there (`Relocate.Tidy`). `larp nvprofile` writes the NVIDIA
shader heap for both programs in one run, and the System tab's Graphics for larp sets and checks both.

`larp cpu-level` prints `v3` or `base`: whether this processor runs `larp-avx2.exe` (ask `larp.exe`; in `larp-avx2.exe`
the answer is always `v3`). A run's log says which program runs (`cpu build`).

## Launcher

`scripts\build-launcher.ps1` builds `target\launcher\dilih-stable.exe` (`larp-launcher.exe` before 1.4; the
.NET Framework compiler every Windows 10/11 has), with `target\icon\larp.ico` as its icon: build larp first
(without it the launcher builds with no icon, and a warning). Put it beside `larp.exe`, or
in the folder above a `bin` folder holding it. It asks for the game's exe once,
and starts `larp.exe run "<exe>" --console <console> --execute -- -skipToIIS`
Keys (`launcher\Shortcuts.cs`, 1.4): Ctrl+1 to Ctrl+6 the tabs in the sidebar's order, Ctrl+Enter Play (not while a
text field has the focus), Esc a dialog's Cancel or Close (the key editor's only when it is not recording a key); the
tabs' and Play's tooltips name them. Screen readers (`launcher\Accessible.cs`): each row's control is named by its
label and described by its help's first sentence, the painted ones (`Picker`, `NavButton`, `UnderTabs`, `UnderList`)
say their role and value, buttons add their help's first sentence.
The main window has Play and what players change (resolution, display mode,
HDR, upscaler and its quality, frame generation, frame rate cap, console,
first person, the picture options and the game's screen effects); Advanced has
the rest (HUD placement and scale, the performance panel's position and size, intro, button prompts,
frame generator, DLSS sharpener, priority, precompile, log, further switches,
the cache, data and Streamline folders, the mouse and keyboard bindings, the
precompile, shader heap and low-end buttons). A row is a list (its open list
tags the default and says a line about each value), segments or a slider; a
right click puts it back to its default. The settings the F10 menu also has
(upscaler, its quality, sharpening, exposure, frame generation and generator,
frame rate cap, texture detail, first person, HUD placement and scale, the performance panel's position and size)
and the Ray tracing row (the sun's and local shadows, the structures' quality and the moving and distant-light
shadows together) are written to the game's `settings.ini` and read from it, so the launcher and
the F10 menu show and change the same values; the others are given as `LARP_*`
variables. It moves the game's window onto the chosen display and makes it
borderless there (Alt+Enter). `dilih-stable.exe --print-env > file` writes
what Play would start (arguments, variables, settings.ini values) and starts
nothing; `scripts\test-launcher.ps1` tests the rows against larp's source.
The Ray tracing row's Auto (the default) writes `default` for its five keys: larp's defaults or the game's own for the console
chosen (see Console defaults). Its other presets (Ultra, High, Medium, Low) keep sun and lamp shadows Low and set the
structures and the two switches (Ultra, High and Medium set values the consoles don't use by default and ask first);
a mix made in F10 shows as Custom and Play leaves it alone.
1.4: every launcher row's default is the console's own (the tiers, the Low-end button and `LARP_SMALL_CARD_PROMPT`'s
question are gone). Once, at the first start of 1.4 (`reset_14=done` in `launcher.ini`), a 30 fps cap becomes 60 and
the upscaler quality Performance; the Play tab says what changed (`reset_14_note`, until closed). On a card under 9.5 GB (8 GB and
less) the System tab's Card memory check offers Texture detail 2 levels down, Frame generation Off and
`LARP_SMALL_CARD_TRIM=1`, after asking; its Texture detail check recommends 2 levels down under 9.5 GB, the same
threshold and level (`SystemChecks.SmallCardGb`, `SystemChecks.TextureAdvice`; its button opens the row, nothing is changed by itself). Further switches marks a line without `=`, or with a name not in
`launcher\known-switches.txt` (every `"LARP_..."` in larp's sources; `scripts\known-switches.ps1` writes it), in yellow.
Theme (1.4): Settings > Advanced > Theme (Dark, Light, High contrast, OLED black) and Accent colour (orange, blue,
green, purple, red, pink), `theme=` and `accent=` in `launcher.ini`, change the launcher's colours at once (every tab
and pop-up) and are written to settings.ini as `ui_theme` / `ui_accent` and given as `LARP_THEME` / `LARP_ACCENT`
(only when not Dark / orange). With Windows' High Contrast on the launcher uses Windows' colours whatever the theme;
High contrast without it is black, white and yellow. `scripts\launcher-shots.ps1 -Theme light -Accent blue` draws the
views in a theme. Updates: the launcher's first start asks once "Check for updates when the launcher starts?" (Yes / No; Esc or
closing is No; owner 12-12). Until it is answered no request is made. Yes (`update_check=on` in `launcher.ini`): the
launcher asks GitHub's API for the latest release once at every start (network access: one anonymous request, a
generic User-Agent, nothing of the PC sent). No (`update_check=off`, Settings > Game & Folders > Check for updates at
start: Off) or `LARP_LAUNCHER_NO_UPDATE_CHECK=1` (which also skips the question): never by itself. A value already in
`launcher.ini` is the answer: nothing is asked. A newer release shows a banner at the top of Play ("dilih-stable X.Y
is available", the installed version, the download's size, "Checked against SHA256SUMS before install") with **Update &
Restart** and **Later** (`update_later` in `launcher.ini`: hidden until a newer version than that one). Without a
banner, Play's top line has this version and a small **Check for updates** link (the only such button; it shows a
version put off with Later again).
Console defaults (1.4, from Nipeno's launcher 1.3.4 PR): asked once at the first start of a player with no settings from
before (`tier_chosen` in `launcher.ini`: the preset used, or `kept`), and from Settings > Graphics > Console
defaults...: Series S, Series X, dilih (the settings dilih-stable is tested and tuned with, the benches' own: Series X with
Upscaler quality Quality, Sharpening, Ray Reconstruction and frame generation off, frame pacing off, `bvh_quality=low`,
`shadow_soft_shadows=low`, `reflex` at default: off without frame generation), PlayStation
5 and PS5 Pro (from a datamine of the console versions' settings: PS5 as Series X; PS5 Pro with
`global_illumination_quality=high`, Ray tracing Ultra: `bvh_quality=ultra`, `rt_lod_light_shadows=on`, sun and lamp
shadows Low, soft shadows larp's Low). The button matching the card is picked first (Series S on a laptop GPU or a card
under 9.5 GB). Each sets Console, Texture detail (full, the console's own, whatever the card) and Ray tracing and writes `global_illumination_quality` and
`shadow_soft_shadows` (`default` takes the line out); the table is `launcher\Defaults.cs` `ConsolePresets`.
CPU build (1.4): Settings > Advanced > CPU build (`cpu_build=` in `launcher.ini`), Auto (the default) or Standard.
Auto: Play and Prepare shaders start `bin\larp-avx2.exe` where the processor has AVX2 (`larp cpu-level` of `larp.exe`
says `v3`, asked once a session, hidden, at most 2 s), the file is there and is not over an hour older than `larp.exe`
(one left from another version); otherwise, and on any error or timeout, `bin\larp.exe`. Standard always starts
`larp.exe`. `launcher.log` says which and why (`CPU build: ...`), as does each run's log, the bug report's
`system.txt` and `--print-env`; the System tab lists it. `larp nvprofile` runs with the same program (the driver
profile names it), and Windows' graphics setting (System > Graphics for larp) is set for both.

| Switch | Default | Effect |
|---|---|---|
| `LARP_CPU_BUILD=standard` | unset (Auto) | The launcher starts `larp.exe`, never `larp-avx2.exe`: CPU build's Standard sets it for the run, and Further switches (`CPU_BUILD=standard`) or the launcher's own environment set it too. A run names it in its `cpu build` line. `apps/larp/src/cpu_level.rs`, `launcher/CpuLevel.cs` |

Settings: `%LOCALAPPDATA%\dilih-stable\launcher\launcher.ini`;
logs (larp's output, `precompile.log`, and `launcher.log`: what the launcher did by itself, such as data and cache moved
into the install): `%LOCALAPPDATA%\dilih-stable\launcher\logs`. Before 1.4 it was `%LOCALAPPDATA%\larp-launcher`: its
`launcher.ini` and `backups\` are copied once (each file checked, none overwritten), the old folder left as it is.

The player's folders: `LARP_CACHE_DIR` and `LARP_DATA_DIR` default to the install's `cache\` and `data\` again (owner
12-12; the install is the folder above larp.exe's `bin\`; larp-core `config::default_dir`, launcher `Settings.Default`).
1.4.0 used `%LOCALAPPDATA%\dilih-stable\cache` and `\data` (`config::USER_DIR`): while the install has none of its own
(data: no saves, the package's `settings.ini` does not count; cache: no file) and that folder has, that one is used.
The launcher asks once at the start (`launcher\Relocate.cs`, `launcher.ini` `install_folders` = `moved` or `kept`):
Move here (a rename on the same drive; else copied, checked by file count and sizes, then deleted; the install's own
folder replaced when it is only the package's (its `settings.ini` as packaged, no file in `cache\`), else moved aside
into `update\<name>-before-move-<date>`; only when it fits with 2 GB to spare, Keep first under
25 GB left) or Keep using AppData (sets `data_dir` and `cache_dir`). The launcher's Cache folder and Data folder
(`cache_dir`, `data_dir`) choose others; a Data folder elsewhere gets saves (when it has none) and each title's
`settings.ini` from the install's `data\` (`launcher\Seed.cs`; larp.exe: `larp_core::seed`), each file checked,
nothing overwritten; with no `settings.ini` anywhere the launcher writes its built-in copy of
`package\data\7952987A\settings.ini`. A `settings.ini` equal to that one is not "settings from before" (a fresh
install is still asked for the console's defaults). Save backups, save sets, `launcher.ini` and the logs stay in
`%LOCALAPPDATA%\dilih-stable` (shared by every install, kept when an install is deleted). `DILIH_STABLE_HOME` moves
the launcher's user folder (the tests).

## The save manager (Saves tab)

`launcher\Saves.cs` reads larp's XGameSave containers (`crates\larp-hle\src\modules\xgamesave.rs`):
`<data>\7952987A\saves\<user>\<configuration>\<name made safe>~<FNV-1a of the name>\v<N>\{manifest,0,1}`. The game's
slots are the `SARC####` containers (`SARC0015` its autosave); `Player` and `SettingsProfileSettings` are its profile.
A slot's label is the UTF-16 text in its `Save Game Header` blob, as the game wrote it ("(Autosave)
Company Cars"), read only: after some binary bytes (at byte 36 in the game's headers), so `Saves.HeaderLabel` takes the
longest plausible run (printable ASCII or Latin-1, mostly ASCII, two letters at least) read at both byte alignments,
else the list shows "Slot N". The list is newest first by larp's container time (the manifest's), the time larp gives the
game for each container; the game also keeps its own save time inside the header, so **Play this save** does not
touch any file: it says the newest is what Continue loads and to load another from the game's Load Game. Export zips
a slot's current version with its path from the saves folder; Import (a zip or a folder) is checked first
(`Saves.Check`: every file a manifest or a numbered blob of one version, each folder the name larp gives its
manifest's name, nothing more or less; #350) and refused with the reason otherwise. Duplicate copies the blobs as a new
container in the first free `SARC0000`-`SARC0014` (only larp's manifest names it). Copy from another folder
(`Saves.FindIn`, `Saves.CopyIn`; from Nipeno's launcher 1.3.4) finds the saves in a folder picked (`data\7952987A\saves`,
`7952987A\saves`, `saves` or the folder itself), lists its slots to tick, and copies each as Duplicate does into the
next free slot of the configuration folder here, never over a slot; too few free slots, or a slot of these saves, is
refused before anything changes, and the other folder is only read. Delete moves the container into a
backup of its own. Save sets: `%LOCALAPPDATA%\dilih-stable\save-sets\<name>\saves`; the set in use
(`launcher.ini` `save_set`, Main by default) is the game's folder, Switch set moves it into its set's folder and the
other in. Every change backs up all saves first into `%LOCALAPPDATA%\dilih-stable\backups\saves-<date>-<time>-before-<what>`;
Restore a backup lists those and the launcher's older `launcher\backups`. Nothing while larp runs.

## Updating

The saves, settings and cache are the install's (`data\`, `cache\`): **Update to X.Y** keeps them in place. A new
version unzipped into a folder of its own starts without them: when its data folder has no saves yet and an older
folder beside it (with `data\`) has some, the launcher asks once a start: "Found dilih-stable <version> in <folder>,
with saves. Copy its saves and settings into this version's data folder ...?" (Bring over, Not now, Don't ask again).
That, or Settings > Game & Folders > **Bring over from an older version…** (a folder picker on the newest older
folder beside this one), opens a dialog with what that folder holds:

- Saves and settings (`data\`): only while this data folder has no saves; copied file by file and checked
  (`Seed.Data`), nothing here overwritten, the old folder unchanged.
- Compiled pipelines (`cache\pipelines\blobs-*`) this cache lacks: moved when both are on the same drive
  (instant), else copied with a progress bar and Cancel (unticked when the drive is short of space).
- Keys (`bin\bindings.ini`, 1.4): offered only when the old one is 1.4's kind (it binds actions by name) and differs
  from the new version's; 1.3's `controls.ini` and simple layout are not brought over (see Keyboard and mouse). The
  keys replaced here are kept as `bindings.ini.before-carry-over-<yyyyMMdd-HHmm>` (not when they were a built-in
  layout as shipped: those are replaced; the same for a `settings.ini` as packaged).

A Cache folder or Data folder chosen inside the old folder goes back to the default first. Nothing in the old folder
is deleted. A game folder (`shaders.rpf` or the game's `.exe` in it) or the launcher's own folder is refused. The
rows then show the carried `settings.ini`: a row new in this version keeps its default, a key this version no longer
has is left out.

## Shaders are prepared before play

The game makes some 83,000 pipelines (its shaders put together with the
card's state). Made while it plays they stutter; made with the game closed
they take every core and nothing waits. So the launcher's Play first runs
`larp precompile --if-needed --progress` with the game's switches, shows
"Preparing shaders" with the step (translating the game's shaders, making
pipelines), the count, a bar and the time left, and starts the game when it
is done. Cancel starts the game at once: it makes what is missing itself, and
the next Play goes on where this one stopped.

larp keeps a stamp beside the pipeline list (`precompiled.txt` in the cache's
pipeline folder) and does the work only when it is stale:

- first install (no stamp yet);
- a larp update (its translation key, or larp.exe itself);
- a game update (the size or time of a shader file it reads: `shaders.rpf`,
  the exe and the two DLLs);
- a driver or card change (the blob folder is named by the adapter and the
  driver version);
- other `LARP_*` switches that change the translation key;
- new pipelines the last session created or drew with (only the list is
  gone through then; the game's files are not read again).

With nothing stale it answers in about 3 seconds (most of it making the
D3D12 device the translation key depends on) and no window shows. A first
install has no pipeline list yet, so only the translations are made; a
pipeline needs the state a run records, so the first session makes its
pipelines while it plays, and every Play after it makes them before the game
starts. (The game's own files hold 52 compute programs, none of them one of
the 2,682 the game creates, so none are made from the files.)

The setting is Advanced > Prepare shaders and the F10 menu's Display page
(`prepare_shaders` in settings.ini): auto (when needed, the default), on (a
full check at every Play) or off. Advanced's Prepare shaders button does a
full check now. Its output goes to `precompile.log` in the logs folder.

## The cache cleans itself (1.3)

What grows in the cache folder (`cache\` beside the launcher, or `LARP_CACHE_DIR`):

- Translated shaders (`shaders\<key>`): one set per translator key, which is the translator's code, larp's
  version and every switch the translation reads. A larp update that changes the translator writes a whole new
  set (1.3: all ~5,400 shaders), and so does every combination of Further switches that changes a translation.
  Up to 1.2 the sets were mixed straight under `shaders\` and never deleted.
- Compiled pipelines (`pipelines\blobs-windows-v1-<card>-<driver>-<mode>-sdk<runtime>`): one folder per card,
  driver version and D3D12 runtime, so every driver update starts a new one (several GB). Inside a folder a
  pipeline is named by its shaders' code, so a translator change leaves the old pipelines behind.
- Capped already: DirectStorage's decoded store (`dstorage\`, `LARP_DSTORAGE_CACHE_GB`, 8 GB). Small and kept:
  the pipeline lists beside the blob folders, the patched program images (`images\`, one per game version).

At every start of the game, a few minutes in (at least 2, once the shader set and the pipeline folder are
open), a thread in Windows' background mode (lowest CPU and disk priority, never in the way of the menu or the
game) deletes everything this build cannot use, by one rule for shader sets and for pipeline folders:

- kept: the set this run uses (a kind the run has not opened by then: the one used last); every other set goes:
  other versions and switch combinations, the shaders of 1.2 and older, pipeline folders of other drivers, cards
  or runtimes. Going back to an older version or switch costs one translation and compile of what changed, as an
  update does;
- in the pipeline folder in use: pipelines no run read in the 60 days before the previous run (a run touches the
  week-old pipelines it reads; this starts once a folder has been watched for 60 days);
- temporary files a crash left, older than a day;
- over the cap (`LARP_CACHE_MAX_GB`, 24 GB by default for the whole cache folder; `0` no cap): the pipelines of
  the folder in use read least recently, but none read in the last 7 days (those would only be compiled again);
  the shader set in use is never trimmed.

"Used" is a marker file (`.larp-last-used`) a run writes into the set when it opens it. Only folders of larp's
own layout inside the cache folder are deleted (`shaders\<16 hex digits>`, the old `shaders\<2 hex digits>`
folders, `pipelines\blobs*`); links are not followed; the game's files, saves and settings are never touched.
The log has one line: `cache: freed 3.21 GB (2 old set(s): ...); 9.80 GB left (cap 24.00 GB ...)`.

| Switch | Default | What it does |
|---|---|---|
| `LARP_CACHE_PRUNE=0\|dry` | on | `0`: nothing is deleted at the start of a game; `dry`: the line says what would be deleted. |
| `LARP_CACHE_MAX_GB=<GB>` | 24 | The cache folder's cap; `0`: none. |

The launcher's Folders page shows the cache's size and has **Clean old cache**: `larp clean-cache` with the
game's switches, the same rule with the sets used last as the current ones (`larp clean-cache --dry` only says).

## The pipeline lists after an update (LARP_CACHE_LISTS_ON_UPDATE, off; 1.4 dev)

The lists beside the blob folders (`cache\pipelines`: `created-pipelines.bin` and `created-shaders.bin`, the game's
pipelines as it created them with its shaders; `used-pipelines.txt`, the ones a run drew or dispatched with;
`quad-pipelines.txt`, the ones a draw asked a dithered-fade variant of; the chunks' `chunk-*.txt`) name each pipeline
by the game's own bytes, not by a translation: they hold for every larp version and translator switch, and a new
translator replays them. Nothing in them is deleted by larp. What a translator change makes stale is the stamp
(`precompiled.txt`): its `mode all` says every listed pipeline has its compiled blob, and a blob is named by the
translated code, so after the change only the pipelines whose translation came out the same have one (all of them
when only the version number changed, none when every translation did).

Unset, the first Prepare shaders after such a change (`larp precompile --if-needed`) makes every listed pipeline,
the never-drawn ones too (some 90,000 with their variants), and in play the chunks make any listed pipeline ahead, compiling it, while the old stamp says `mode all`.

`LARP_CACHE_LISTS_ON_UPDATE=trim` (off by default; `keep` or unset: as before):

- every list is kept;
- a `larp precompile --if-needed` with lists there whose stamp is of another translator (or none), or whose lists
  were last checked for another (`lists-key.txt`), makes what `--used-only` makes: the used pipelines, their
  variants and every compute pipeline, which is what the game's start holds for and what play draws (some 10,000).
  Its stamp says `mode used`, so the next Prepare shaders makes the rest; one cancelled goes on where it stopped.
  Advanced's Prepare shaders button (no `--if-needed`) still makes all;
- in the game the stamp's `mode all` is believed (the chunks then make ahead pipelines no run used) only when it is
  of this translator and this blob folder; else the chunks make ahead the used ones only;
- `lists-key.txt` beside the lists keeps the translator they were last checked for (written by the run and by a
  whole precompile). A change is said once: `pipeline lists: written for translator <old> (...), this run's is
  <new> (LARP_CACHE_LISTS_ON_UPDATE=trim): every list kept (...)` in the game's log, `precompile: pipeline lists
  written for translator <old> ..., this precompile makes the used ones and every compute pipeline (N of the
  list), the next one the rest` in `precompile.log`.

Timing lines, with the switch set (`keep` or `trim`): the end of the menu's hold (`pipelines: every queued one is
made, the title gets its input`) says `held_s` (from the game's first pipeline), `compiled` and `from_blobs`
(always); then `pipelines in play: the world is in` (`s_after_the_hold`), and at 1, 3, 5 and 10 minutes after it
`pipelines in play: since the world came in` with `compiled`, `from_blobs`, `compiled_from_scratch_in_play`,
`made_on_title_threads`, `title_waited_ms`, `title_waits_of_20ms_or_more` (hitches) and
`draws_skipped_while_made` (pop-in). `precompile.log` says the translation's seconds (`N of them translate (S s)`)
and the whole time (`precompile: N pipelines in S s`).

## The F10 menu and the performance panel (F1)

F10 opens the settings menu over the game; F1 (or F9, as before) shows the performance panel. Both are drawn in larp-dilih's own
look (graphite, cut corners, ember accent) with Chakra Petch, Inter and JetBrains Mono, which `bin\fonts` holds
(`scripts\get-runtime.ps1` puts them beside a checkout's `larp.exe`; `LARP_FONTS_DIR` names another folder;
without them Windows' Segoe UI and Consolas stand in). Text is rasterised at the output's size.
`LARP_OVERLAY=0` draws no panel at all: no menu (F10 does nothing), no performance panel, no pipelines' progress.

Themes (1.4): every panel larp draws (the menu, the performance panel, the pipelines' progress and the notices at the
top) takes its colours from one palette (`crates\larp-gpu\src\overlay\theme.rs`), the same presets as the launcher's
Settings > Advanced > Theme and Accent colour (`launcher\Ui.cs`, `Theme.Colours`). Dark with orange is the look above,
colour for colour and with the same opacities (92% menu and top panel, 72% see-through performance panel). Light is a
light grey (not white) at 96% / 90%, so its dark text stays readable over a bright scene; High contrast is black, white
and yellow at 96% / 90% (its accent is always yellow); OLED black has a pure black ground at Dark's opacities. Body text
keeps 4.5:1 or more over black, grey and white scenes on the menu in every preset (`theme.rs` tests print the figures).
settings.ini's `ui_theme` (dark, light, contrast, oled) and `ui_accent` (orange, blue, green, purple, red, pink) keep
them; F10's Performance overlay page has them as Menu theme and Menu accent, taken at once.

| Switch | Default | What it does |
|---|---|---|
| `LARP_THEME=dark\|light\|contrast\|oled` | settings.ini's `ui_theme` (dark) | The in-game panels' theme at the start, over settings.ini's. It fixes nothing: F10's Menu theme still changes it (and saves it to settings.ini). The launcher gives it from its Theme row, only when that is not Dark. |
| `LARP_ACCENT=orange\|blue\|green\|purple\|red\|pink` | settings.ini's `ui_accent` (orange) | The in-game panels' accent at the start, as `LARP_THEME`. High contrast uses yellow whatever it says. The launcher gives it from its Accent colour row, only when that is not orange. |

- Performance panel: frame rate and time, the frames' graph, lows, the card, **CPU** (the game's share of the whole
  processor, all its cores, and the whole system's, with a bar of both; read four times a second with
  `GetProcessTimes` / `GetSystemTimes`), memory and pipelines. Compact: frame rate, the game's CPU share and frame
  time. F1 and F9 are not passed to the game; with `LARP_FIRST_PERSON_KEY=F1`, F1 stays first person's.

- Pages: Display, Upscaling, Ray tracing, Detail (the game's own detail settings), Frame generation, Controller,
  DualSense, World, Performance overlay, Controls (rebind keys), About. A row's RESTART mark: taken at the next start; UNTESTED: the game reads it, its
  effect here is not known; ENV: a `LARP_*` variable fixes it.
- A player's run shows only the rows F10 can change: a setting held to one value (sun and lamp shadows Low) or
  one this card offers one value of, one a `LARP_*` variable fixes for the run (a launch variable, the launcher's Further switches)
  and the experimental ones (the untested group, rows labelled "(untested)") are hidden, their values applied
  as before; a page with nothing left (Ray tracing) is skipped, and a page with hidden rows ends with "Some
  settings are hidden: DEV=1 in the launcher's Further switches shows all." Rows greyed out by another row stay.
  In a developer's run (`LARP_DEV=1`) every row shows, as before.
- Pad: up / down move, left / right step the value (A sets it, B cancels), Y back to default, LB / RB pages, B
  closes. Keyboard: arrows, Enter, Escape, Delete or Backspace, Page Up / Page Down or Tab. The game gets no input
  while the menu is open.
- Each settings page ends with **Reset this page** (the rows shown on it) and **Reset all pages** (every setting,
  hidden rows too; not the Controls page's keys): the first A asks, a second A within 3 seconds puts them back to
  default, larp's own defaults first (1.4, #330). A setting a `LARP_*` variable fixes is left alone. "Default" on a
  row gives larp's default at once (up to 1.4 it kept the game's own value until the next start).
- Performance overlay (F1 or F9 shows the panel): `perf_position` (top left, top centre, top right, bottom left, bottom centre, bottom right),
  `perf_size` (75% to 200%), `perf_layout` (full, compact: frame rate and time alone), `perf_background`
  (see-through, solid), and every panel's colours: `ui_theme` (Menu theme: dark, light, contrast, oled) and
  `ui_accent` (Menu accent: orange, blue, green, purple, red, pink); taken at once.
- Controller: `pad_first_person_hold` (off, on; at once, see First person), `button_prompts` (auto, xbox, playstation, keys), `pad_rumble` (on, off), `ds_triggers` (on, off),
  `ds_trigger_strength` (100%, 75%, 50%, 25%), `ds_haptics` (on, off), `ds_lightbar` (magenta, red, amber, white,
  off); taken at the next start; their `LARP_*` variables win (see PlayStation controllers).
- About: the version (`LARP_VERSION`, which the launcher gives) and a row that opens the log folder
  (`LARP_LOG_DIR`, which the launcher gives, else the settings file's folder).

## PlayStation controllers (PlayStation 4 and 5)

A DualSense, DualSense Edge or DualShock 4 works over USB or Bluetooth, without Steam Input or DS4Windows. larp
reads a DualSense or DualShock 4 with its own HID reader (since 1.3, `LARP_DS_HID` below) and every other pad through
SDL3 (`SDL3.dll` beside `larp.exe`: the tester package has it in `bin\`, a checkout gets it from
`scripts\get-runtime.ps1`; `LARP_SDL_PATH` names another folder). Without SDL3.dll, pads come from XInput and a
PlayStation pad from larp's own reader, only while no Xbox pad is connected; the log says so at the start, and the
launcher's Controls page too. The log names each pad at the start (`host pads: connected (SDL)`, with its type).

- Button prompts: `button_prompts = auto` (the default) follows the device you use: keyboard keys with mouse and
  keyboard, the pad's buttons with a controller (PlayStation symbols for a DualSense or DualShock 4, else Xbox's).
- Rumble (`pad_rumble`, `LARP_RUMBLE=off`): on by default, for every pad; the PlayStation version's split of the
  game's single-strength rumble between a DualSense's two motors (`larp_loader::ps5_rumble`). An Xbox One or Series pad
  gets the game's trigger rumble on its trigger motors. Rumble boost (`ds_rumble_boost`, `LARP_DS_RUMBLE_BOOST`, F10
  DualSense page): 100% (the default, the game's), 150%, 200% or 300% on a PlayStation pad's two motors, each at most
  its full speed.
- Adaptive triggers (`ds_triggers`, `LARP_DS_TRIGGERS`): on by default when a DualSense is connected at the start.
  The game's PlayStation effects (weapons' resistance and break points, slopes, trigger vibration) on L2 and R2, the
  R2 notch at 70% of the pull in cars (`larp_loader::vehicle_notch`), and the light bar colours the game sets. The
  game's trigger rumble (gunfire, the engine, the road) buzzes over a resistance the game holds on that trigger, and
  the resistance comes back when it stops (`ds_trigger_buzz = off` keeps the resistance alone).
  `ds_trigger_strength` (`LARP_DS_TRIGGER_STRENGTH`): 100% (the game's), 75%, 50%, 25%. `LARP_PAD_EFFECTS_LOG=1` logs
  the R2 notch's decisions.
- `LARP_DS_HID` (on by default since 1.3; `LARP_DS_HID=0` gives these pads back to SDL as in 1.2.4): a DualSense or
  DualShock 4 is read and driven by larp's own HID reader even with SDL3.dll there; SDL keeps the other pads. The
  log says `host pads: left to larp's HID reader` for each. The reader's output report: the motors (legacy rumble emulation, full range), the trigger effects (every mode,
  vibration 0x26 too), the light bar and the first player's light, the Bluetooth CRC; pads connected later; the
  triggers let go on exit.
- Haptics (`ds_haptics`, `LARP_DS_HAPTICS`): on by default since 1.3 (`ds_haptics = off`, launcher Haptics Off or
  `LARP_DS_HAPTICS=0` turns them off). The game's PadHaptics sounds play on a DualSense's actuators through its
  4-channel USB audio device; without one larp looks for it every few seconds and plays nothing; `LARP_HAPTICS_GAIN_DB` (default 8), `LARP_HAPTICS_LOG=1`.
- Haptics over Bluetooth (test) (`ds_bt_haptics`, `LARP_DS_BT_HAPTICS`, F10 DualSense page, live): on by default
  since 1.3 (`ds_bt_haptics = off` or `LARP_DS_BT_HAPTICS=0` turns it off), and only with Haptics on. Without a
  DualSense on Bluetooth it only looks for one every few seconds. Bluetooth gives the pad no audio device, so the same haptics (after the volume,
  boost, softening, strength and comfort rows) go to it as a PS5 sends them: report 0x32, 32 stereo frames of 8-bit
  sound at 3000 Hz in each, 93.75 reports a second, from a thread of its own; the motors, triggers and light bar keep
  their own report. While the motors run the pad plays their rumble on the actuators instead, over USB too (Motor
  rumble 0% leaves them to the haptics). `LARP_DS_BT_HAPTICS_BUFFER` (16 to 255, default 48: the pad's buffer, lower plays sooner and
  drops out sooner), `LARP_DS_BT_HAPTICS_GAIN_DB` (default 0, over the USB volume). The log says `haptics over
  Bluetooth: started`; with `LARP_HAPTICS_LOG=1` or `ds_debug_log` a `haptics over Bluetooth: levels` line every 5 s.
  The report's format is egormanga's SAxense research (see CREDITS).
- Light bar (`ds_lightbar`, `LARP_DS_LIGHTBAR`), a DualSense's and a DualShock 4's: by default the game's colours with
  a PlayStation pad connected at the start (the PlayStation version's magenta, police red and blue); `red`, `amber`,
  `white`, `magenta` or `#RRGGBB` fix a colour; `off` leaves the pad's own. A DualShock 4 gets the light bar and
  rumble only (no trigger effects, no haptics, no PS5 rumble split).
- Release: the triggers are let go and the motors stop while the game is not the window in front, and when it ends
  in any way (exit, a crash, Ctrl+C, the console closed).
- `larp pads` lists the connected pads and exits (no game, no GPU): a line for SDL3.dll, then
  `pad <type> <source> <name>` each (source `sdl-usb`, `sdl-bluetooth`, `hid-usb`, `hid-bluetooth`, `xinput`); the
  launcher runs it for its Controls page. `larp pads --test` also rumbles each pad (heavy, then light motor) and
  shows the game's light bar colours on a PlayStation pad, one step a line: a quick check for a player's report.

From larp-frontier RC1 (`gameinput/ps5_trigger.rs`, `haptics.rs`, `larp-loader` `vehicle_notch.rs`,
`ps5_rumble.rs`), which carries larp 1.2.0's PS5 controller work from a community fork's pull request #273 (CREDITS.md names it); the SDL path, the
focus release, the strength and the launcher's line are ours.

## Keyboard and mouse (larp-frontier's, 1.4)

Since 1.4 larp-dilih's keyboard and mouse is larp-frontier's (cuddlyblanket/larp-frontier, GPL-3.0-or-later; see
CREDITS.md), taken as it is: its config format and its default keys. larp-dilih's own (controls.ini's situations,
the stand-in pad of 1.3, the F10 Controls page of 1.3, the camera director read, fast swipes on the window's
thread, the 1.3 live prompts) is gone; git history has it.

**Native mouse and keyboard** (the launcher's Controls > **Mouse and keyboard**, on by default; options key `mnk`):
the game reads the keys and mouse buttons itself, through its own keyboard-and-mouse device and controls
(Night6767's native-truekeys, MIT), from `bin\bindings.ini` beside `larp.exe`. The launcher makes it from the
default layout at the first Play and gives larp `LARP_MNK=1`, `LARP_MNK_BINDINGS`, `LARP_NATIVE_INPUT=1`,
`LARP_NATIVE_BINDINGS` (the file), and `LARP_MAP_MOUSE=0` when the file says `MenuMouse = off`. Since 1.4.1 it no
longer gives `LARP_MENU_POINTER=hover` (the pointer that moves the focus in the game's menus): with it some players
crashed opening the pause menu, Options or F10. `LARP_MENU_POINTER=hover` in Further switches turns it on; it now
waits while the F10 menu is open and for a second after it opens or closes, waits for the game's screens to hold
still, and calls the game's menu helpers only on objects whose vtable and called entry lie in the game.

- **bindings.ini** (repository: `crates/larp-hle/src/modules/gameinput/bindings.txt`, the Default control scheme's
  layout, and `bindings-classic.txt`, Classic's): settings lines (`Sensitivity`, `InvertY`, `NativeAim`, `MenuMouse`,
  `AimedSensitivity`, `TurnCap`, `Acceleration`), controller rows (`A = Space, Enter`: the game uses those keys for
  everything the button does) and actions by name (`INPUT_RELOAD = R`; `none` first takes the button's keys off the
  action; `Axis INPUT_X = plus, minus` for an axis, `Mouse` among them for the mouse as that stick while the game asks
  for one; `key @ INPUT_X` makes the mapping in action X's context; `Alias` names a hashed action). `# ` starts a
  comment. Read at the game's start.
- **Defaults** (Default scheme): W A S D move, the mouse looks 1:1, Mouse1 shoots, Mouse2 aims, Space (or Enter)
  jumps, Shift runs (LS), Ctrl crouches (B), F melee (X), E interacts and enters vehicles (Y), R reloads, Q cover,
  Tab weapon wheel, C or Mouse3 looks behind, M map, Esc or P pause, the arrows the D-pad, the wheel steps weapons,
  1-9 and 0 pick weapon slots, X switches shoulder, G quick throw and detonate, V camera view, H headlights, comma
  and full stop the radio; in a vehicle W/S drive, the mouse buttons shoot and aim, Space handbrake; aircraft W/S
  throttle, A/D yaw, Num8/Num5 pitch, Num4/Num6 roll; bicycle W pedal, Shift sprint, H bell; parachute Q/E brakes,
  F detach. Classic: A = Shift, B = F, X = Space, LS = Ctrl.
- **Changing keys:** the launcher's Controls page > **Change keys...** (a situation, then a row's keys and the key, mouse
  button or wheel notch; + adds one; written at once), **Open bindings.ini**, **Reset controls** / **Classic keys** (the file kept as
  `bindings.ini.bak`); in the game **F10 > Controls**: the mouse sensitivity, the sensitivity when aimed in and the
  turn speed cap (Left/Right at once, A types a number), then every binding (A, then the key or mouse button;
  written at once, taken at the next start; Esc cancels). Folders > Mouse and keys can point at a bindings.ini of
  your own.
- **The mouse:** the camera turns 1:1 (raw input, `mouselook`: no acceleration, no smoothing, no dead zone; not a
  choice, the Mouse and keyboard row's help says it); `Sensitivity` scales it, `AimedSensitivity` while
  the right button is held (`LARP_AIM_DIRECT=0`: through the stick instead), `TurnCap` caps the degrees a frame (none by default since 1.4, so
  mouse look is 1:1; `LARP_NATIVE_TURN_CAP`), `LARP_NATIVE_CAMERA=1` turns it through the game's look actions instead. Menus answer
  the pointer by hover and click; the world map is dragged and zoomed (`mapmouse`, Darner's map hooks;
  `LARP_MAP_MOUSE=0` off, `LARP_MAP_DRAG_SENS`, `LARP_MAP_DRAG_INVERT`, `LARP_MAP_WHEEL_INVERT`). The launcher's
  **Look sensitivity** (`LARP_MOUSE_LOOK_SCALE`) and **Aiming sensitivity** (`LARP_MOUSE_AIM_SCALE`): 0.05 to 5, times
  the file's / F10's own (1.0, nothing set, the default; greyed with Mouse and keyboard off). `LARP_MOUSE_ACCEL=1`
  (developer only, no row): bindings.ini's `Acceleration` applied again, the look then not 1:1. **F2** frees the
  pointer and takes it back. **Keep the mouse in the window** (on; `LARP_MOUSE_CONFINE=0` off): the pointer stays in
  the focused window in menus, the map and F10 too. `LARP_MOUSE_TRACE=1` writes `logs\mouse-trace-<time>.csv`.
- **Vehicle camera** (`LARP_VEHICLE_AUTO_CENTER`): `auto` (centres behind the vehicle once the mouse is still
  1.5 s), `off` (stays where turned) or `on` (the game's own).
- **Controllers with mouse and keyboard on** (larp-dilih's, kept from 1.3 on top of larp-frontier's native input):
  the keys take the pad entries' second sources, so the pads' sticks, triggers and buttons are fed to those sources
  too (`LARP_NATIVE_PAD_STICKS=0`, `LARP_NATIVE_PAD_TRIGGERS=0`, `LARP_NATIVE_PAD_BUTTONS=0` turn each off), and the
  pad's right stick adds to the mouse's camera outside the weapon wheel.
- **Mouse and keyboard off:** larp's plain keyboard stand-in pad (gamingwithhomie's, `LARP_CONTROLS=auto|mnk|pad`),
  with keys from a `controls.ini` in larp-frontier's flat format (`jump = SPACE`, see larp-frontier's
  `docs/controls.example.ini`; `LARP_CONTROLS_INI`, else beside the package, else beside `larp.exe`). A
  `controls.ini` of larp-dilih 1.3 (with `[situations]` or `keys | how` lines) is not read: the log says
  `controls.ini is larp-dilih 1.3's keymap (sections) ... ignored` and the defaults are used.
- **Controls > Play with** (the launcher's first Controls row, 1.3.2): **Keyboard & Mouse** (the default; nothing
  set, `LARP_CONTROLS` stays `auto`, a pad still plays when picked up) shows the rows above and the key bindings'
  buttons; **Controller** sets `LARP_CONTROLS=pad`, gives none of the mouse and keyboard variables (`LARP_MNK`,
  `LARP_MNK_BINDINGS`, `LARP_NATIVE_INPUT`, `LARP_NATIVE_BINDINGS`, `LARP_MENU_POINTER`, `LARP_MOUSE_CONFINE`,
  `LARP_VEHICLE_AUTO_CENTER`) and shows the controller's rows (rumble, hold for first person, the DualSense rows).
  Button prompts shows in both. Further switches still win.

| Switch | Default | What it does |
|---|---|---|
| `LARP_BIND_CAPTURE=old` | new way | F10 > Controls' key capture as before 1.4: it starts only after a poll with every key let go and reads keys by poll alone. The new way (unset) starts once the keys held when it began (Enter always) are let go, and keeps the first fresh key or mouse-button press the window's messages show while it listens, so a tap shorter than a poll is bound. Repeats, F10, the Windows keys and a late copy of the Enter that began it are not taken. The messages are only noted: every one still goes on to the window. After suren1013's PR #342. |
| `LARP_WHEEL_POINTER=1\|<counts>` | off | With `bindings.ini` on and native mouse and keyboard off (`LARP_NATIVE_INPUT=0`; native input has its own wheel pointing), the weapon wheel's mouse is a pointer: the sum of its motion, held inside the circle, kept between polls, so the selection stays when the mouse stops (the plain stick drops to the middle 40 ms after it stops). It starts in the middle each time the wheel opens and rests when a pad was used last. `1`: 60 counts from the middle to the rim; a number from 8 to 2000 sets them. After suren1013's PR #342 (`radial.rs`). |
| `LARP_KEY_QUARANTINE=1` | off | A key held when one of the game's menus, its pause screen or its map closes is kept from the game (its keyboard readings and native input's own key reads) until it is let go, so the Esc, Enter or Space that closed it does not pause, confirm or jump again in the world. Only a menu open 150 ms or more counts; a menu that opens again frees the keys; the move keys (`MoveUp`, `MoveDown`, `MoveLeft`, `MoveRight`, `Sprint` in bindings.ini; W, A, S, D without it) are never held back; getting in or out of a vehicle is no menu. The phone is not detected as a menu. Mouse buttons already work this way. After suren1013's PR #342 (its quarantine, here only at a menu's close). |
| `LARP_MENU_STICK_MOUSE=1` | off | With `bindings.ini` on: on the game's menus (not the map, not F10, not with F2's free pointer), while the `StickMouse` key is held (Alt when no `StickMouse` key is bound and no line binds Alt; Alt+Tab and Alt+Enter don't count), the mouse is the right stick, for menu screens that turn a camera with it. The pointer stays where it was, hidden, until the key is let go. Native mouse and keyboard gets the stick through its right-stick sources, the stand-in pad on its right stick. After suren1013's PR #342 (its Alt+mouse menu stick). |
| `LARP_MOUSE_LOOK_SCALE=<0.05-5>` | 1 (unset) | The launcher's Look sensitivity: the 1:1 mouse look's speed times this, on top of bindings.ini's `Sensitivity` / F10's Mouse sensitivity. Still 1:1 at every value. |
| `LARP_MOUSE_AIM_SCALE=<0.05-5>` | 1 (unset) | The launcher's Aiming sensitivity: the look while aimed in (right mouse button) times this, on top of `AimedSensitivity` / F10's. |
| `LARP_MOUSE_ACCEL=1` | off | Developer only, no launcher row: applies bindings.ini's `Acceleration` line again (a faster move turns further a count). Off, the mouse look is 1:1: raw counts, no acceleration, no smoothing, no dead zone. |

## Ultrawide and other monitor shapes

From the community repository gamingwithhomie/larp (see CREDITS.md). Nothing
here changes a 16:9 output on a 16:9 monitor.

- A 16:9 output on a monitor of another shape (a borderless window over a 21:9,
  32:9 or 16:10 monitor) is drawn with black bars instead of stretched, and the
  F10 menu and corner panels keep their shape. `LARP_STRETCH=1` stretches as before.
- The output size is the `resolution` option: see "Resolutions" below. Any size
  but the game's own five 16:9 modes becomes the game's own display mode on the
  retail build (1.0.2.1): the world is rendered at that shape, the HUD and menus
  stay a centered 16:9. Use it with the window borderless on a monitor of that
  size (launcher: Window). On another build such a size is not made native (a
  warning in the log) and the game takes its nearest own mode.
- `hud_placement` (`centered` | `screen edges`, `LARP_HUD_PLACEMENT`) and
  `hud_scale` (`50%` to `150%`, `LARP_HUD_SCALE`), live in the F10 menu and in
  the launcher: with such an output, the radar goes to the screen's left edge
  and/or is made smaller or larger. Upstream's experimental virtual HUD
  (`LARP_EXPERIMENTAL_VIRTUAL_HUD`, the whole HUD on a wider stage) is not ported.
  Only the radar and what sits in its corner move; the crosshair stays centred (`LARP_HUD_GROUP=old`: the
  pre-1.3 rule; `LARP_HUD_LOG=1`: a `hud group:` log line for each draw the radar's group would move).
- `LARP_DISPLAY_MODE=borderless` starts the window borderless over its monitor,
  as Alt+Enter does (for scripts; the launcher's Window row does the same).
  `fullscreen` is taken as borderless (exclusive full screen shows nothing with
  this swap chain).
- The window's title bar follows Windows' dark or light app theme (`LARP_DARK_TITLE`: unset or `auto`; `1` always
  dark; `0` leaves it as Windows draws it). Darner's `theme.rs` by way of cuddlyblanket/larp-frontier.
- `monitor` (settings.ini, F10's Display page; `LARP_MONITOR`): the monitor the window opens on, in its middle:
  `primary` (the default, where Windows puts it) or its number in Windows' order (1 to 4); the variable also takes
  a device name such as `\\.\DISPLAY2`. Borderless (Alt+Enter, `LARP_DISPLAY_MODE`) then covers that monitor. Taken
  at the next start (cuddlyblanket/larp-frontier c1a7ca039).

## Resolutions

`resolution` (settings.ini, the F10 menu's Display page, the launcher's
Resolution; `LARP_RESOLUTION` wins over the file) takes:

- `auto`, the default for larp.exe on its own: the main display's desktop size.
  The launcher's default stays 2560x1440; it offers Auto, larp's sizes, the
  display's own modes and Custom (a WxH typed in).
- Any `WxH` from 1280x720 to 8K's pixels (7680x4320) and up to 16384 wide, or a
  shorthand: `720p`, `936p`, `1080p`, `1200p`, `1440p`, `1600p`, `4k`/`2160p`,
  `5k`, `8k`. Listed: 16:9 (1280x720 to 7680x4320), 16:10 (1920x1200,
  2560x1600, 3840x2400), 21:9 (2560x1080, 3440x1440, 3840x1600, 5120x2160) and
  32:9 (3840x1080, 5120x1440, 7680x2160), plus the display's modes.
- Each side is rounded down to a multiple of 8 (as all the game's own modes are):
  1366x768 runs as 1360x768, 1600x900 as 1600x896. The log says so.
- Narrower than 16:10 (4:3, 5:4): the 16:9 size of that width with black bars
  above and below (1600x1200 runs as 1600x896); the game is drawn for 16:9 and
  wider. 16:10 runs natively, its HUD a 16:9 fitted to the width.
- Wider than 4K (3840) or above 4K's pixels (5120x2160, 5120x1440, 5K, 8K,
  7680x2160, 3840x2400) the game renders at most 3840 wide and 4K's pixels, and
  DLSS or FSR upscales to the output, DLAA included: 5120x2160, 5120x1440 and
  5120x2880 at DLAA render at 75% a side, 8K and 7680x2160 at 50%. Wider than
  3840 the game's lighting leaves a dark band at the right edge (issue 228); the
  pixel limit is the 32,767 16x16 tiles of render size that the game's indirect
  dispatches hold (`indirect::SPLIT`). The log's `resolution     render size at
  most 75% of 5120x2160 a side` line says when it applies.
- A size the layer cannot use (`banana`, `800x600`) is reported in the log and
  auto is used: the resolution never stops the game from starting.
- It is read at the start: an F10 change takes effect at the next start.

| Switch | Default | What it does |
|---|---|---|
| `LARP_EXTRA_RESOLUTIONS=1` | off | Seven more sizes in the lists: F10's Display > Resolution and the launcher's Resolution row (Play and Settings > Graphics): 16:9 3200x1800; 16:10 1280x800, 2880x1800, 3200x2000; 32:10 3840x1200; three 16:9 displays 5760x1080, 7680x1440. Only the lists change: a size is still picked by hand, and any size above already works typed in. Launcher: `EXTRA_RESOLUTIONS=1` (or `LARP_EXTRA_RESOLUTIONS=1`) in Further switches, or the variable set before the launcher starts; Further switches win (`=0` there turns it off), it is read when the launcher opens (reopen it after a change), and Play gives it to the game so F10 lists the same. Off, the list is as before, 5120x2880 included; a display mode or the saved size still shows. At 7680x1440 the render-size limit above gives a DLSS Quality input of 3840x720, not the 5120x960 the launcher's quality names say. After IBKR-BouncyBot's PR #349 (`resolution.rs` `EXTRA_PRESETS`, `Launcher.cs` `Settings.ExtraSizes`). |

The back-buffer pool (`apps/larp` hooks `backbuffer_pool`) is sized for the
run's output: 192 MiB up to 4K, 270 MiB at 5120x2880, 480 MiB at 8K.

## First person, intro and movies

- `first_person` (F10 menu, F7, `LARP_FIRST_PERSON=on`; game build 1.0.2.1,
  by Christopher Helmbold): the title's own first-person camera, on foot and
  driving. Off by default; F7 switches it and saves it, so a stuck first-person
  view after an update is F7 (or `first_person = off` in `settings.ini`).
  `LARP_FIRST_PERSON_KEY` moves it to another key (`F1`..`F12`, a letter or a
  digit) or `off`. The Kerosene mod menu also opens on F7 under larp builds: with
  it loaded, set e.g. `LARP_FIRST_PERSON_KEY=F8` (launcher: the extra box), or F7
  switches the view and opens the menu at once.
- The game's View button (camera) cycles third-person views only: Close, Medium, Far, Close, on foot and in a
  vehicle (the hood view is passed over; game build 1.0.2.1). First person is F7, or holding View on a controller
  (a launcher option). `LARP_VIEW_FIRST_PERSON=1` puts First Person back in the cycle (in a vehicle in the hood
  view's place, the camera at the driver's head; after a community fork, see CREDITS.md). The game's hidden menus (`LARP_GRAPHICS_MENU=1`, off
  by default) never add it. The game's "first person off" flag is hidden only while larp's first person holds the
  view, so F7 works with the cycle's first person off.
- `pad_first_person_hold` (launcher Controls row, F10 Controller page, at once;
  `LARP_PAD_FIRST_PERSON_HOLD=1`), off by default: holding a controller's camera
  button (View; Create or the touchpad press on a PlayStation pad) half a second
  switches first person on and off as F7 does (the same switch, not the game's
  camera cycle), and the game gets no press from that hold: the controller's way
  into first person. A shorter press is held back until the button comes up,
  then given to the game as a short press (about two frames), so taps still cycle
  the third-person views. In the game's menus, the map, pause and the F10 menu
  the button goes through untouched. Every pad larp reads (SDL, XInput, the
  PlayStation reader) and either Keys reach; a key bound to View is not affected.
- The launcher's Intro row: Skip (default, `-skipToIIS`) or Play. Movie skipping
  (`LARP_SKIP_INTRO=1`, `LARP_SKIP_BINK=1` or `=all`) works only in a developer's
  run (`LARP_DEV=1`): it gave players green TV screens, so a player build always
  plays the game's movies.

## Quality of life (1.2.4)

Ported from other larp repositories (GPL-3.0-or-later), each credited in `CREDITS.md`.

- Photo mode's photos are saved (larpcity/larp #1010 by Geckomacabre): the game's screenshot call
  (`XAppCaptureTakeScreenshot`) saves the next picture shown, larp's panels left out, whole, as
  `photo_<date>_<time>_<ms>.png` in `larp photos` in the Pictures folder, or in `LARP_PHOTO_DIR`. 8-bit and 10-bit
  pictures; with HDR10 on, the photo holds the screen's PQ values (not tone mapped). The game's gallery does not
  list them.
- First-person field of view (larpcity/larp #1871 by reqlay): `first_person_fov` (F10 Display, live;
  `LARP_FIRST_PERSON_FOV`) `game` (default) or 70 to 120 in steps of 5, the horizontal field of view at 16:9 (Hor+).
  A hook on the first-person camera's finalize routine (title+0x420C260, its prologue checked) rewrites the vertical
  field of view the camera wrote, keeping the share aiming (down to 1/16) and sprinting (up to +35%) take of it. One
  value on foot and at the wheel (the PR's separate vehicle row is not ported). The hook is placed on build 1.0.2.1
  and does nothing at `game`.
- Exit Game in the pause menu (larpcity/larp #613 by muhammed-aksoy): `exit_game` (F10 Display, RESTART;
  `LARP_EXIT_GAME=0|1`), on by default since 1.3 RC4.1 (`exit_game = off` or `LARP_EXIT_GAME=0` turns it off; on
  other game builds than 1.0.2.1 nothing is placed). Slot 8 of `StateDispatchScriptEvent`'s vtable (its function and prologue
  checked) ends the title for `EXIT_GAME` as the close button does (`lifecycle::end_title`); every other event goes to
  the title. The item shows because DirectStorage reads of up to 64 KiB that hold its binding exactly
  (`pause_menu.DataProvider.ExitGameVisible`) get `SavingAvailable` in its place (15 bytes in memory; nothing on
  disk). With the option off neither is touched.
- Launcher: the game's .exe picked without `shaders.rpf` beside it is questioned (a wrong file or a half-copied
  game) before it is kept (the idea of hawttawtyprincess's launcher 1.0.6/1.0.7 setup checks; our code).
- Owned add-ons (DLC you own): the launcher's Owned add-ons row (Advanced page) gives `LARP_OWNED`; without the
  launcher, settings.ini's `owned_addons = 9PN4LLBR8RCH, ...` (read once at the start). The first set of
  `LARP_OWNED_DURABLES`, `LARP_OWNED`, `VICTORY_OWNED_DURABLES`, `owned_addons` wins (an empty one too); `none`
  turns it off. Store IDs are 12 letters and digits; other words are logged and skipped. Only the listed durables
  get a licence. Each add-on the game asks about is logged once with the answer, then one line with all asked so
  far and the granted ones, commas between, ready for the row; the F10 About page's Owned add-ons row shows them.
- The full default key layout: see Keyboard and mouse without bindings.ini (situations, how each is told,
  the keymap in `keymap.txt`).

## HDR, exposure, button prompts, mod-menu hold

From gamingwithhomie/larp dfb445b01 (HDR10 and exposure were already here; the
launcher now has rows for them).

- `LARP_HDR=1` (launcher: HDR): with Windows' HDR on for the display, the game
  renders HDR and larp presents HDR10 at the display's brightness
  (`LARP_HDR_MAX_NITS`, `LARP_HDR_PAPER_WHITE` 80 to 500 nits for the HUD, 150).
  With an interface plane of its own (a custom resolution) the game gives the HUD
  plane first and the HDR10 scene second: the scene is the base and the HUD is
  laid over it in PQ (before, HDR10 never turned on: black start screen, washed
  out picture). The display asked is the first one in HDR on any card; the swap
  chain carries HDR10 metadata at the display's peak; the F10/F3 panels show at
  paper white; DLSS-G, FSR FG and MVFG treat the HDR10 picture as PQ.
- `exposure` (F10 menu, live; `LARP_EXPOSURE` -2.0 to +2.0 EV).
- `LARP_EXPOSURE_READ_SYNC=1|hold` (off; a test switch, 1.3): for auto-exposure hunting (the picture dims and
  brightens over and over, most at night). The game measures the scene's light on the card into small float
  targets and reads the measurement back on the CPU a frame later, alternating between two targets. Off, the read
  gets whichever copy of the target has arrived: the newest write's if the card has finished it, else one two frames
  older (zeros before the first), so the delay changes from frame to frame. `=1`: the read gets the newest write's
  copy, waiting up to 4 ms for it (said once if the wait runs out; then the newest copy that has arrived, never an
  older one than the last read got). `=hold`: never waits; until the newest write's copy has arrived the read gets
  the last value again (at most 2 reads in a row). Only the read-Mapped float targets of at most 16 texels are
  touched (the log names each one at its first read), not the water, the trail map or the 1k block. A line every 5 s
  (`exposure reads (LARP_EXPOSURE_READ_SYNC=...)`): reads that got the newest write, 1 write older, 2+ older, never
  written (zeros), holds, waits and their total ms, and frames from the copy's recording to the read.
  `LARP_EXPOSURE_READ_LOG=1` gives the same line with the switch off (nothing changed).
- **HDR tone mapping before the HUD** (`hdr_tonemap` in settings.ini, the launcher's and F10's Display page, `LARP_HDR_TONEMAP`;
  off by default): with HDR on, the game's final composite (its twelve `PS_Composite` variants) and its PQ output's
  highlight shoulder are replaced by hdr-larp's (sov87, GPL-3.0-or-later; RenoDRT and the grading after RenoDX by
  clshortfuse, MIT): `renodrt`, `aces`, `dice`, `reinhard` or `game` (the game's curve with the grading) to the display's
  peak, without the game's second highlight curve. It sits under the HDR10 output above: only the scene before the
  HUD changes; the HUD keeps its paper white. Live rows: `hdr_peak_nits` (`display` or nits), `hdr_game_nits` (the
  scene's white, 203), `hdr_black_floor`, `hdr_highlights`, `hdr_shadows`, `hdr_contrast`, `hdr_saturation`,
  `hdr_vignette`; by variable only: `LARP_HDR_EXPOSURE`, `_HIGHLIGHT_SATURATION`, `_BLOWOUT`, `_HUE_CORRECTION`,
  `_GRADE_STRENGTH` (`crates/larp-gpu/src/tonemap.rs`). The replacements are read only when a tone mapper is chosen at
  the start (one turned on in F10 from off is marked RESTART, its rows "restart to apply"), from `<hash>.pixel.hdr.dxil`, built from the local shaders' `replace-hdr` folder (not `replace`: a build
  of another branch refuses names it does not know there). Their pipelines get a root parameter of 16 constants
  (`b13 space50`), filled at each draw. From cuddlyblanket/larp-frontier (a2dc2ee10, 4b46e2e40).
- `LARP_PROMPTS=auto|playstation|xbox|keys` (launcher: Button prompts; settings.ini `button_prompts`, F10's
  Controller page): `auto` (the default since 1.3 RC4; `last` and `follow` say the same) follows the device used
  last: key caps after a key, a mouse button or the mouse moving at least 12 counts in one burst, the pad's pictures
  after a pad's button, a trigger past a quarter or a stick pushed past half way (it counts again once back inside
  the dead zone, so a drifting stick does not count; Windows' own gamepad keys from an Xbox pad are the pad's). The
  pad's pictures are those of the pad used last: PlayStation symbols for a DualSense or DualShock 4 (larp's own
  reader, or one SDL names so), else Xbox's; before any pad was used, PlayStation if one is connected at the start.
  It starts with the pad's pictures when a pad is connected at the start, else with the keys'. The switch is at once
  and shows in each menu or HUD part the game loads after it (cuddlyblanket/larp-frontier 7cf416bd8). With pads only
  (mouse and keyboard off) `auto` shows the pad's pictures. `playstation`, `xbox` and `keys` always show those; `keys`
  shows key caps of the keys `bindings.ini` binds (the first key bound to each control). Since 1.4 this is
  larp-frontier's: the switch shows in each menu or HUD part the game loads after it (1.3's live switch of prompts
  already on screen, `LARP_PROMPTS_LIVE`, is gone); the pad's pictures still follow the kind of pad used last.
- `pad_hides_cursor` (settings.ini, F10 Controller page; `LARP_PAD_HIDES_CURSOR`), on by default: while a pad
  plays and the game's window has the focus (any window size), the mouse cursor hides; moving the mouse a few
  pixels, a mouse button or a key shows it again. `off` / `0` keeps the cursor. From CNF's larp 2026-12-06e by way
  of larp-frontier.
- `LARP_TRAINER=1`: shares a page with a Z-ROX mod menu so the pad's D-pad, A, B,
  LB and RB move the menu, not the game, while it is open (needs a mod loader).

## Logs for a bug report

The launcher's **Save a bug report** (under Play) makes one `larp-bug-report-<time>.zip` on the Desktop and shows it
in Explorer: the newest log (and the one before it if it is from the last 24 hours), the game's `settings.ini` and
`crashes.log`, the bindings file in use, `launcher.ini`, `BUILD.txt` and a `system.txt`
(Windows, processor, RAM, cards and drivers, displays and refresh, versions). No saves, no cache, nothing from the
game folder, no file over 50 MB (named in `system.txt`); the Windows user name in paths becomes `<user>`. Since 1.4 it
has `saves-tree.txt` too: the names under the saves folder, no contents (see Saves below). Nothing is
uploaded. Since 1.3.3 the logs the launcher writes, `precompile.log` and each `larp-*.log`, have `<user>` in place of
the name as they are written (issue #309), the same way. Every 5 minutes the log has a `heartbeat:` line (average fps, 1% low, frames over 50 ms, card memory and
private bytes, the settings fingerprint, which a `settings       fingerprint` line names when it changes), and
the window, display, sound device, controllers and the game menu's setting changes are logged as they happen.

How much the log says (`LARP_LOG`, the launcher's Log row):

| `LARP_LOG` | Launcher | What the log keeps |
|---|---|---|
| unset (or `minimal`) | Minimal (the default) | Every info line until the game world runs (the first frame of 500 draws or more: startup facts, the settings and switches lines, loading). From then on: warnings and errors from everything, and the info lines of `larp_gpu::host::meter` (the 5 s fps and present-time lines), `larp_gpu::heartbeat`, `larp_gpu::memwatch`, `larp_core::live`, the input script's line, `larp_gpu::dlss`, `larp_gpu::dlssfg` and `larp_gpu::host::present` (rare swap chain lines); about 30 lines a minute. The counters behind the dropped 1 s and 5 s summary lines (fed heap writes in place, view pass, Loom, buffer objects written in place) stop counting then. A log line says when it switches. Diagnostics builds log in full unless `LARP_LOG=minimal`. |
| `full` | Full (for bug reports) | Every info line all along, as before 1.4 (diagnostics builds: also the layer's debug lines). For testers, and for runs whose switches report in the log (`LARP_CARD_TIMES` and the like). |
| `info` | | The same as `full` (a plain filter, as before). |
| `warn` | Warnings only | Warnings and errors, plus the heartbeat and memory watch lines. |
| any other filter | | Taken as written (`LARP_LOG=warn,larp_gpu::host::meter=info`). |

A launcher that saved Log = Full before 1.4 stored it as `info`, which is Minimal now. Log files have no colour codes.
Crash and stall reports (`crashes.log`, `stalls.log`), hitches and device-removed reports are warnings or errors, or
files of their own, and are kept at every level.

The card's clock (the performance panel's GPU % row, and a debug line) starts only once the panel (F1) has been
shown in the run, or with debug logging, `LARP_CARD_TIMES` or `LARP_GPU_PROF`; until then no submission pays its extra
fence signal, lock and the clock's four threads' wake-ups, and the GPU row stays hidden (it shows a second after the
panel first opens). `LARP_CARD_CLOCK=always` runs it from the first submission, as before 1.4.

`larp zip-logs` puts the newest logs (`LARP_LOG_DIR`, the launcher's `%LOCALAPPDATA%\dilih-stable\launcher\logs`, the
program's own `logs`; eight from each), the game's `settings.ini` and `crashes.log` (under `LARP_DATA_DIR`), the
launcher's `launcher.ini` and the `.ini` files beside larp.exe into one `larp-logs-<time>.zip` in the first logs
folder, with the Windows user name taken out of every `C:\Users\<name>` path (any case, either slash). UTF-16 logs
are read too. From cuddlyblanket/larp-frontier (`apps/larp/src/ziplogs.rs`).

The game itself is kept offline: it reaches nothing outside this PC, and its own crash reporter writes no dump and
uploads nothing (the log has `network: the title's request to <host> refused (offline)` once per host, and
`minidump not written (offline ...)` after a crash). Dumps from older versions (30 to 50 MB) can be deleted:
`<LARP_DATA_DIR>\7952987A\temp\00000000-0000-0000-0000-000000000000.dmp`, by default under the install's `data\`.
`LARP_TITLE_NETWORK=1` lets the game reach the network again, for testing only.

## Saves (1.4)

Saves are in `<data>\7952987A\saves\0009000000000001\<configuration>\`, one folder per save slot named
`<name>~<16 hex digits>` with its versions `v1`, `v2` and so on inside. At every start larp reads that folder and
never removes anything in it but its own leftovers (`<slot>~<hash>.gone`, a deletion's). Up to 1.4 any folder there
without `~` and `.` in its name was taken for the old one-file-per-blob layout of larp's first versions: its top-level
files were copied into a new slot and the folder was removed whole, so a folder dropped in by hand lost its
subfolders (issue #350). Since 1.4:

- a folder is converted only if it has exactly the old layout's shape: its name is a slot's name (not a version's
  `v<N>`), it holds only files (no subfolders), each a save file with no `.` in its name or the `.display` file, at
  least one save file and no `manifest`;
- the copy is read back and compared (the same files, bytes and display name) before anything else happens, and the
  old folder is then **renamed** `<name>.migrated-<yyyymmdd>-<hhmmss>`, never deleted; a slot of that name that is
  there already and holds something else keeps both;
- any other folder is left as it is, with one log line: `saves: left alone (not a save layout): <name> (<why>)`.

When the game opens its saves the log has one line with the slots found and the folders not read as a save, with
why, names only: `saves: configuration <id>: 2 save slot(s) found (Player, SARC0000); 1 folder(s) not read as a save:
SARC0015 (holds folders)`. The bug report has `saves-tree.txt`: the file and folder names under the saves folder
beside the `settings.ini` it sends (no contents, no sizes; the Windows user name in a name becomes `<user>`). The
launcher's Data folder picker refuses the game's own `7952987A` folder, a saves folder (`7952987A\saves`, or a
folder holding a player's 16-digit folder) or anything inside them, and keeps the folder it had.

| Switch | Default | What it does |
|---|---|---|
| `LARP_SAVE_MIGRATE=0` | on | Old-layout folders are left as they are too (a log line names each); nothing is converted. |

## Memory speed line

At the start larp reads the memory modules' rated and configured speeds (SMBIOS, read-only, no administrator
rights) and, where they run more than 200 MT/s below their rating, prints a line that XMP or EXPO may be off in the
firmware. `LARP_NO_ADVISOR=1` silences it. From cuddlyblanket/larp-frontier's `advisor.rs` (`apps/larp/src/advisor.rs`).

## No GPU upload heaps (a PC on Windows 11 22H2 or 23H2)

D3D12 GPU upload heaps (card memory the processor maps, over a large BAR) need Windows 11 24H2 or newer with
Resizable BAR on; on 22H2 and 23H2 (builds 22621 and 22631) every card reports none, Resizable BAR or not. Without
them larp keeps in the PC's memory, read by the card over the PCIe bus: the windows of title memory outside buffers
(root views, vertices, indices; up to 4 GB), the directory of title memory by address that the ray-tracing walks
read, the lists' scratch memory and the views' stride tables; the fed graphics heap and buffer objects go up through
the copy queue (`LARP_HEAP_DIRECT` and `LARP_OBJECT_DIRECT` need the heaps).

`LARP_CARD_MAP=off` makes a PC that has the heaps run that way, for measuring it: every one of those buffers is made
where a PC without the heaps makes it, and nothing else changes (the start still says "GPU upload heaps (ReBAR) yes";
the line `card memory the CPU maps: off (LARP_CARD_MAP=off), as on a PC without GPU upload heaps` marks the run).
`LARP_CARD_MAP=cvv` does the same but leaves the NVIDIA CPU-visible VRAM path below open.

`LARP_STAGE_WINDOWS=1` (off by default, for measuring): a window outside buffers that is not mapped in card memory
(no upload heaps, `LARP_CARD_MAP=off`, or no room) gets a side in the card's own memory, as title buffers of 1 MB and
more have: the refresh fills its buffer in the PC's memory as before, the ranges it changed are copied to the card's
side before each submission, and shaders read it in the card's memory instead of over the bus; what shaders write
there is found by the card's compare of the declared ranges. Up to 4,096 MB of such sides (8,192 with
`LARP_BIG_CARD_COPIES=1`), within the layer's card budget, counted apart from the title buffers' 1,024 MB. Works on
any card. The walks' directory and the lists' scratch memory are not staged (CVV covers them,
`LARP_CVV_FALLBACK`). The first staged window is said in the log; the memory debug line counts them.

## NVIDIA CPU-visible VRAM

`LARP_CVV=1` (developers only, with `LARP_DEV=1`; by feng; no longer a launcher or F10 option): where Windows offers no GPU upload
heaps (RTX 20; Windows 10 or before 24H2 on RTX 30/40/50), larp maps card memory
for the processor through NVAPI's CPU-visible video memory, on a discrete NVIDIA
card whose BAR1 is over 256 MB (Resizable BAR). Off by default; then `nvapi64.dll`
is not loaded and nothing changes.

`LARP_CVV_FALLBACK=1` (off by default; not held back for developers): the same CPU-visible VRAM, but
only where it replaces the PC's memory and never GPU upload heaps: on a PC without upload heaps (Windows 11 22H2 or
23H2), or with `LARP_CARD_MAP=off` simulating one, on a discrete NVIDIA card whose BAR1 NVAPI reports over 256 MB.
The windows outside buffers, the walks' directory, the lists' scratch memory, the views' stride tables and buffer
objects written in place are then in the card's memory. The decision is said once at the start (`LARP_CVV_FALLBACK=1:
...`), and F10's CVV row shows it.

## No vignette

Off by default. `LARP_NO_VIGNETTE=1` (or Vignette: Off in the launcher) leaves out the
title's vignette, the darkening toward the screen's edges: in the twelve builds of its
final composite pixel program (`PS_Composite` and its variants) the test of the
vignette's strength is made to skip the tint, the path the title takes with a strength
of 0 (`crates/larp-shader/src/emit/by_hash/no_vignette.rs`), and the guard of its radial
edge colour (the constants from 0x220, also in `PS_LateComposite`) always skips it
(`crates/larp-shader/src/emit/postfx.rs`, Darner's `DARNER_NO_VIGNETTE`). Nothing else in
the picture changes. Only those programs are translated anew; with the switch off no
translation or cache key changes.
`LARP_NO_VIGNETTE=tint` leaves out the darkening only and keeps the radial edge colour
(a player missed focus mode's waves toward its target with Vignette: Off in 1.2.3; that
block is the suspect, not yet confirmed). Set it in the launcher's Further switches.

## Screen gradient, screen overlay, lens flare, depth of field

All off by default (the launcher's Screen gradient, Screen overlay, Lens flare and Depth of
field rows, On = the game's look). Each patches the title's programs before translation, only where a
program has exactly the shape looked for (`crates/larp-shader/src/emit/postfx.rs`, ported
from Darner PR #483). Only the programs a switch changes are translated anew, once; with the
switches off no translation or cache key changes.

| Switch | What it removes |
| --- | --- |
| `LARP_NO_SCREEN_GRADIENT=1` | The dark screen edges: the composite multiplies the scene by colour gradients down and across the screen (the timecycle's `postfx_grad_*`, darkest at night); its six multiplies become multiplies by 1, in the composite and in the local-exposure grid's copy (`CS_ComputeLuminanceBilateralGrid`); the six displacement-map builds of the composite, which the ported finder does not match, by hash (`by_hash/no_screen_gradient_dm.rs`) |
| `LARP_NO_SCREEN_OVERLAY=1` | The full-screen texture the composite blends over the picture (constants from 0x480): the blend is always skipped, as with a weight of 0 |
| `LARP_NO_LENS_FLARE=1` | Lens flares: `PS_CalculateGhosts` (the ghosts and halos of bright light) loads its two element counts as 0, and the 16 star-streak passes (`PS_GlareBlurPass_0..7`, `PS_MaskedGlareBlurPass_0..7`) load their direction masks as 0: the game's own path with no elements, black. Ours, by hash (`by_hash/no_lens_flare.rs`), not Darner's |
| `LARP_NO_DOF=1` | Depth of field: each circle-of-confusion clamp (`v_med3_f32 coc, x, -23 or 0, 23`) becomes `coc = 0`, so everything is in focus |

Darner's two executable patches (no aim/speed vignette, no lens flare) are not ported: they
come from ZiZc3's patch (CREDITS.md), which carries no licence. `LARP_NO_LENS_FLARE` is our own, made
in the shaders instead; there is no aim/speed vignette switch.

## Sharpening and picture options

All off by default; with them off the picture is as before.

- `LARP_SHARPEN_MODE=nis|cas` (launcher: DLSS sharpener): which pass sharpens DLSS's picture, or with Upscaler off
  the game's own anti-aliasing's (1.3), at the `LARP_SHARPENING` strength. `nis` (default) is NVIDIA Image Scaling's sharpen-only
  pass; `cas` is AMD FidelityFX CAS's (`crates/larp-gpu/src/cas/`, MIT). Under FFX_HDR CAS
  sharpens a tone mapped proxy of each channel, `x / (1 + x)`, and undoes it after
  (`crates/larp-gpu/src/sharpen.rs`). FSR keeps its own RCAS.
- `LARP_LUMASHARPEN=<0..3>` (launcher: Luma sharpen), `LARP_LUMASHARPEN_CLAMP=<limit>`
  (default 0.035): an unsharp mask on luma (3x3 binomial blur), the change clamped to the
  limit and added to each channel alike.
- `LARP_VIBRANCE=<-1..1>` (launcher: Vibrance), `LARP_VIBRANCE_BALANCE=r,g,b` (default
  1,1,1): saturation raised more in dull colours than in vivid ones, the luma kept; greys
  stay grey; below 0 it takes colour away.

Luma sharpen and vibrance run in one pass of ours right after the title's final composite
(`PS_Composite` and its variants, the programs `LARP_NO_VIGNETTE` changes), on the tone
mapped picture and before the HUD is drawn (`crates/larp-gpu/src/postfx.rs`).

## Pictures-shown cap and frame pacing (larp-frontier)

settings.ini and F10's Display page (`frame_pacing` also the launcher's Frame generation page), taken at the next start
(`crates/larp-gpu/src/framecap.rs`).

- `frame_cap` (`LARP_FRAME_CAP`, off by default): a cap on the pictures the screen shows a second, frame generation's
  included, with any frame pacing. `auto`
  is just under the monitor's refresh (`refresh - refresh x refresh / 3600`: 144 Hz 138, 240 Hz 224), so a screen of
  variable refresh stays in its range; or a number (the variable takes 30 to 360). With frame generation the game's
  own frames are held to the cap over the pictures shown for each. The presents wait for their time (a sleep, then
  a short spin); Reflex's own limit is not used.
- `frame_pacing` (`LARP_FRAME_PACING=off|smooth|cap`, any other text smooth; 1.4, owner: "smooth shouldn't be fps
  limited and cap should be"):
  - `off` (the default since dilih-stable 1.4.1, owner): **no frame-rate cap and no smoothing**. The title's
    `frame_rate` is put at 300 as with `smooth` (start-up line `frame rate     off pacing: no frame-rate cap ...`),
    and each frame is presented as soon as it is ready. A settings.ini that says `smooth` or `cap` keeps it.
  - `cap`: the game's frames are held to `frame_rate` (below: 30, 40, 60 up to 300), at even steps of its interval
    (the title's own interval and the layer's frame clock). The benches run this (`larp_run.py` sets
    `LARP_FRAME_PACING=cap`).
  - `smooth` (the default from the 1.3 playtest to 1.4): **no frame-rate cap**. The title's `frame_rate` is put at 300, the highest it takes, so
    neither its interval nor its game clock's least step holds the game (the start-up line `frame rate     smooth
    pacing: no frame-rate cap ...` says so); `frame_rate` is kept for `cap`, and F10 and the launcher grey its row out.
    A frame that comes out clearly quicker than the game's last ones is held a little before its present: to 0.92 of
    the median of the last 31 frames, by at most a tenth of that median. The median is of the game's own frame times
    (the pacing's waits taken off; loads over 250 ms left out), so it follows the game as it gets faster and comes
    down within about 16 frames of a heavy scene. Even frames are never held.
  - Up to 1.3 `smooth` held every frame to the time 90 of 100 of the last 120 took (and 3 %), under `frame_rate` as
    well, so it held the game below its cap (#341) and came down from a heavy scene over half a minute.
  - Frame generation needs no cap with any. Smooth pacing holds the frames the layer presents itself (no frame
    generation, or Streamline's and Skodar's, which then pace the held frame's pictures themselves); the layer's own
    frame generation (NGX, FSR, MVFG) spreads its pictures over the title's measured frame time (`crates/larp-gpu/src/dlssfg.rs`
    `pacer`), and only `frame_cap` holds there. Reflex sets no frame limit of its own with either.

Ported from cuddlyblanket/larp-frontier (70710131f, 9eda4bcbe, 3e28436d7, b5214a66d, c1a7ca039).

## Frame-rate cap above 60 (larp-frontier, 1.3)

`frame_rate` (settings.ini, F10, the launcher; `LARP_FRAME_RATE`, 30 to 300) takes 30, 40, 60, 72, 90, 100, 120, 144,
165, 180, 240 and 300; it applies only with `frame_pacing = cap` (off and smooth run the title at 300). The title's own frame interval table stops at its display mode's refresh, so above 60 the
layer's frame clock runs at the cap itself (`crates/larp-gpu/src/frame.rs` `ask_frame_rate`; the log's
`frame interval: frame-rate cap changed` line). `frame_cap` above still holds the shown pictures under the refresh.
A `frame_rate` set in settings.ini (or by F10 or the launcher) wins over `LARP_FRAME_RATE`, which is used only while
the file says `default` (the start-up line `frame rate     the settings file's cap wins over ...` says so).

`sync_interval` left at `default` is 1, not the title's 2, where the screen has variable refresh (G-SYNC, FreeSync:
Windows offers presents with tearing allowed): the layer presents without waiting for the refresh there, so the
title's 2 only halved its own rate. A value chosen in settings.ini or F10 stays.

| Switch | What it does |
|---|---|
| `LARP_NO_TEARING=1` | Presents wait for the screen's refresh (no tearing, no variable refresh) and `sync_interval` at default stays the title's 2. Off by default. |
| `LARP_SWAP_BUFFERS=2..4` | At least this many swap-chain back buffers (a generator's own larger count stays), so a present of a generated picture need not wait for a free buffer. Unset by default; from larp-amd 4.6.1. A resize keeps the count the swap chain was made with. |

## Frame generation, DLAA, MFG Unlocker and mods

- **Native with the game's own anti-aliasing, frame generation and sharpening (1.3)**: Upscaler off is the game's
  own anti-aliasing (TAA, its temporal pass `CS_TAA2_Resolve`) at the **Render scale (upscaler off)** row's size
  (settings `scaling_mode`, F10 Upscaling page, the launcher's Upscaling page; `LARP_TAA_SCALE=1/1` or `1.0`): 100%
  (`1/1`) is native, the output's size anti-aliased by the game's TAA with no upscaling; the default is the game's
  own two thirds. Frame generation (DLSS's on RTX 40/50 or with the MFG Unlocker, FSR's elsewhere, MVFG) and Upscaler
  sharpening work with it: their inputs come from the game's TAA pass (its depth and motion vectors; its output is
  sharpened), as they come from DLSS's or FSR's dispatch otherwise (`crates/larp-gpu/src/gametaa.rs`). To play
  native + the game's TAA + frame generation: Upscaler **Off**, Render scale (upscaler off) **100% (native)**, Frame
  generation **2x** (or more), Sharpening as liked. Only the retail build's scene scale is known
  (`apps/larp/src/temporal_scale.rs`); a change in F10 is a frame reset. `LARP_GAME_TAA_VIEWS=output=<slot>/<entry>,
  vectors=<slot>/<entry>,depth=<slot>/<entry>` names the pass's views if the log's `game TAA:` line shows another
  pick is needed. Where the pass reads its output again in the next frame (its history), it is not sharpened (that
  would build up) and F10 says so.
- **DLSS frame generation** (`LARP_FRAME_GENERATION=2x|3x|4x`, `LARP_FRAME_GENERATOR=dlss`) is larp's own through
  NGX by default: `nvngx_dlssg.dll` in the dlss folder, no Streamline folder needed; larp shows and paces the
  frames. RTX 50 gives up to 4x by default (see `LARP_FG_PRESENT_QUEUE` below for 5x and 6x); RTX 40 2x, up to 4x with the MFG Unlocker; RTX 20/30 2x with the MFG Unlocker
  (held to 2x whatever the unlocked model says); a count the card does not give is held to what it gives, said once
  in the log and on F10's line. Cards under 10 GB of their own memory are held to 2x by every generator (3x and 4x
  filled 8 GB cards until the driver reset them; `LARP_FG_SMALL_CARD_ANY=1` lifts it). RTX 20/30 cards without the
  unlocker and GTX cards get FSR frame generation instead (below, "What the card does not have"). `LARP_FG_BACKEND=streamline` uses NVIDIA Streamline instead (its files in `LARP_STREAMLINE_DIR` or a
  `streamline` folder beside larp.exe).
- **The interface out of generated frames**: where the game draws its HUD into the presented picture, the picture
  just before that draw is copied and given to DLSS-G (`DLSSG.HUDLess`) and FSR (`hudless`), so the HUD is not
  interpolated; `LARP_FG_HUDLESS=0` turns the copy off, and `LARP_FG_HUDLESS=auto` (for testing) leaves it off
  only while FSR frame generation runs.
- **MVFG** (`LARP_FRAME_GENERATOR=mvfg`, or 3; settings `frame_generator=mvfg`): larp's own frame generation from the
  game's motion vectors and depth, on any card, 2x to 4x; never the default.
- **DittoSR** (`LARP_UPSCALER=dittosr` or 4, `LARP_FRAME_GENERATOR=ditto` or 4): a second FidelityFX runtime, the
  player's `amd_fidelityfx_dx12.dll` of DittoSR in `dittosr\` beside larp.exe or `LARP_DITTOSR_PATH` (not shipped).
  Its frame generation (one frame, `frame_gen=1` in its `dittosr.ini`) is given the picture without the interface,
  and the interface is put back over its frames unmoved (MVFG's interface pass).
- **DLAA**: `LARP_UPSCALER_SCALE=1.0` (settings `upscaler_mode=dlaa`, the launcher's "DLAA (100%)"): DLSS at the
  output's size, preset K unless `LARP_DLSS_PRESET` names one (E on RTX 20/30 cards, below).
- **DLSS model by card**: RTX 40/50 cards run the transformer presets (M; K for DLAA). RTX 20 (Turing) and RTX 30
  (Ampere) cards, which have no FP8 paths for them, run the CNN preset E in every mode. The log says which and why.
  `LARP_DLSS_PRESET=M` (a letter or the number) picks one on any card. Ray Reconstruction keeps the driver's model
  (NVIDIA's guide has no lighter one for these cards).
  `LARP_UPSCALER_SCALE` also takes a mode's name: `dlaa`, `quality`, `balanced`, `performance`,
  `ultra_performance` (larp-frontier).
- **DLSS features kept across the game's context changes** (`LARP_DLSS_REUSE=1`, off by default): the game makes its
  upscaler context again at frame resets (scene changes, cut-scenes, settings), and making a DLSS feature holds the
  render thread 1.5 to 2 s. With the switch the last two features are kept and the next context asking for the same
  output, render size (or less), kind (DLSS or RR), exposure and flags takes one again, its history reset; a feature
  made anew lets them go. Costs the kept features' video memory meanwhile (cuddlyblanket/larp-frontier e3236731d).
- **MFG Unlocker** (`LARP_MFG_UNLOCKER=1`, or `LARP_MFG_UNLOCKER_DLL=<path>`; the launcher's MFG Unlocker row):
  loads the MFG Unlocker mod's `winmm.dll` (beside larp.exe, in `mfg\`, `%LOCALAPPDATA%\larp\mfg\`; or
  `bin\mfg\MFGUnlocker.dll`, GIMZZY's layout) before the D3D12
  device and NGX are made, for DLSS frame generation on cards NVIDIA does not offer it on. It is a third party's and
  not shipped with larp: the player supplies it, or the launcher's MFG Unlocker button (Frame generation page)
  downloads the latest release from github.com/dashdogy/MFG-Unlocker, checks it against the release's checksums and
  installs it as `bin\mfg\winmm.dll`. `LARP_MFG_UNLOCKER=0` leaves a `winmm.dll` beside larp.exe unloaded.
  The log line "DLSS: NGX's frame generation capability" says what NGX reports, and whether the unlocker was loaded.
- **RTX 40: DLSS 3x and 4x, built in** (`dlss_mfg_unlock = on` in settings.ini, F10's Frame generation page;
  `LARP_DLSSG_UNLOCK=1`; off by default): for DLSS frame generation through Streamline (`LARP_FG_BACKEND=streamline`)
  or Skodar, NVIDIA's model (`nvngx_dlssg.dll`) and Streamline's maximum (`sl.dlss_g.dll`) are changed in memory,
  never on disk, so RTX 40 cards are offered 3x and 4x. Each change is made only where its bytes are found exactly
  once; another version is left alone and 2x stays (the log and F10 say which). RTX 40 has no hardware frame pacing
  past 2x. Not done while the MFG Unlocker mod above is loaded. Taken at the next start. From CNF's larp (after
  dashdogy/MFG-Unlocker, MIT) by way of cuddlyblanket/larp-frontier (`crates/larp-gpu/src/mfg_unlock.rs`). Generated
  frames do not count toward frame rate goals.
- **3x and 4x on RTX 40** (1.4, issue #351): RTX 40's own DLSS frame generation makes 2x; 3x and 4x there come from
  the MFG Unlocker or the built-in unlock above, are not supported by NVIDIA and can hang the card. When DLSS or Skodar
  frame generation turns on at 3x or 4x on an RTX 40 card the log warns once (`... frame generation at 4x: 3x/4x on RTX
  40 is unsupported by NVIDIA and can hang the card; 2x is the card's own maximum`), F10's Frame generation status
  says the same, and the launcher's 3x and 4x have that note with the MFG Unlocker on. `LARP_FG_UNLOCK_CAP=2` (off by
  default) holds DLSS and Skodar frame generation on RTX 40 to 2x whatever the unlockers do. When the card is removed
  (`crashes.log`) shortly after Streamline's frame generation waits timed out (`Wait on gpu fence timed out`, `Pacer
  flush has timed out`, in the minute before), the crash line says `the card stopped responding before the removal
  (frame generation waits timed out first: N of them, the last X s before)`: a hang, not a fault at once.
- **Frame generation comes back after a pause** (`LARP_FG_RESUME`, on; `LARP_FG_RESUME=0` turns all of it off;
  `crates/larp-gpu/src/fgresume.rs`): ten or more presents in a row without a world frame (the map, the pause menu,
  the phone, a loading screen, a skipped cutscene) are a pause. When world frames come back and 90 of them in a row
  have no generated frames, the generator is re-armed: DLSS through Streamline and Skodar are switched off at one
  present and on at the next, the layer's own (DLSS through NGX, FSR, MVFG, DittoSR) make their context again (one
  that was refused or failed is tried again). Where the card's memory was short since the last try (Streamline's
  out-of-VRAM warning, or the card near its budget), its empty heaps are given back first: DLSS frame generation
  checks the budget when it is switched on. While it stays off the next try waits 2 s, then twice as long each time,
  at most 60 s; each pause starts the count anew. The layer's own generators are given up for the run after 6 tries
  in a row without a generated frame (with the switch off, after 8 failed generations, as before). Log:
  `<generator> frame generation: resumed after N s (M presents without generated frames)` (with `rearms`), `... no
  generated frames in the world; re-armed` (Skodar) or `...; its context is made again` (the layer's), and for DLSS
  through Streamline its `paused`/`resumed`/`still off` lines and the stuck retries (`given_back`).
- **Mods**: every `.dll`/`.asi` in `mods\` (beside larp.exe, the folder above, `%LOCALAPPDATA%\larp\mods`) is loaded at
  the start; `LARP_NO_MODS=1` turns that off. `LARP_HOST_NAME=<file name>` shows larp's main module under that name
  while the mods load, for mods that only start in a host program they know.
  Kerosene's larp zip (its `bin` and `mods` folders copied into larp's folder) works as it is: a folder with
  Kerosene's hook DLL gets the hook alone (it loads the `.asi` plugins beside it). Kerosene's menu key is F7.

## VISE: scripts, plugins and file mods

VISE (letilav0's script extender, MIT, github.com/letilav0/VISE) is a script extender and mod loader. It is
not part of larp, and not in the package (owner 12-12; 1.4.0's package had it): the launcher's Add-ons > VISE >
**Install** downloads the newest release only when pressed. Off by default (1.4.0 had it on). `scripts\package-layout.ps1`
refuses any `bin\vise\` file in a package, and `BUILD.txt` says "VISE: not included".

- **Autosave** (ours, opt-in): the package keeps it in `bin\vise-scripts\autosave.luau`, a launcher-owned folder
  outside VISE's (so VISE's Install, Update and Remove never touch it, and VISE never runs it from there); the VISE
  page's Install autosave copies it (checked) into `bin\vise\scripts\` and turns it on like any script, within the
  script limit; Off moves it into `scripts\.disabled\` (`launcher\Autosave.cs`). Nothing else installs it:
  the package has no `bin\vise\` (`scripts\package-layout.ps1` refuses one) and VISE's release has none. A
  copy already in `scripts\` (1.4.0 put it there) stays and shows as installed. What it does: the game's own save (`MISC::_REQUEST_SCRIPT_SAVE`, so the
  normal slots in the data folder) 2 minutes after loading, then every 5 minutes of real time; a refused
  or busy save is tried again 20 s later; the card's text is read from the script's own settings.
- **Install / update:** the launcher's Add-ons > **VISE** card (it shows "Installed: …" or "Not installed.") downloads
  the newest release when Install or Update is pressed, checks it against the release's `SHA256SUMS.txt` and unpacks only VISE's own files into
  `bin\vise\` (`vise_core.dll`, `vise.ini`, `profiles\`, `plugins\`, `scripts\`, `mods\` notes, `licenses\`). It
  never runs anything from the download and leaves out VISE's `xinput1_4.dll`, installer and tools. On an update
  your `vise.ini`, scripts and `mods\` files are kept, and each plugin stays where you put it.
- **Folders** (all in `bin\vise\`): Luau scripts in `scripts\` (reloaded when you save them), C++ `.asi` plugins in
  `plugins\` (a plugin in `plugins\disabled\` is not loaded), loose-file and streaming overrides in `mods\` and
  `mods\stream\`, VISE's log in `vise.log`.
- **Menu:** F4 or Insert (with a pad: RB + D-pad Left) opens VISE's trainer menu in the game.
- **Parts (the VISE page, Add-ons > VISE > Manage VISE; `launcher\PageVise.cs`, `launcher\ViseParts.cs`):** with
  VISE installed, each plugin (`plugins\*.asi`) and script (`scripts\*.luau`) has a row with an On / Off switch. The
  page is not a sidebar tab: it belongs to Add-ons (which stays lit) and has nothing to show before VISE is installed. VISE loads only the files directly in those folders (its core and
  `vise-luau.asi` scan no subfolder), so off is VISE's own way: moved into `plugins\.disabled\` or
  `scripts\.disabled\`, never deleted, never over another file. 1.4.0's `plugins\disabled\` counts as off and is moved
  into `.disabled\` once. VISE's own plugins are the ones `VISE-files.txt` names; other plugins and every script but
  `autosave.luau` show as "your own"; Open folder opens `bin\vise\`. The first time the page is shown (`launcher.ini`
  `vise_parts`), all plugins are turned off and the player turns on each. Turning on a script past VISE's limit
  (`[luau] max_scripts` in `vise.ini`, 8 by default) is refused, as VISE's menu does. The examples
  (`scripts\examples\`) are never run by themselves and are left to VISE's in-game menu (Luau Scripts). VISE's Update
  puts a new plugin in `plugins\.disabled\` and keeps each file where the player put it; a script turned off is not
  put back on (`Vise.Place`).
- **Keyboard and mouse:** VISE's own keyboard-and-mouse plugin (`vise-mnk.asi`) starts in `plugins\.disabled\`, so
  larp's keyboard and mouse stay in charge; turning it on asks first (the two would both drive the game).
- **On / off:** off by default (larp: on only with `LARP_VISE=1`; the launcher's Add-ons > VISE > **Load with the
  game**, stored as `vise`, gives `LARP_VISE=1` or `0`). A player who turned it on (or pressed Install) keeps it on. With no `bin\vise\vise_core.dll`, or a core that fails to load or start, the log says why
  and the game goes on without it. The log says `VISE loaded (version …) from …`, or why not.
- **Updates and bring over:** Update to X.Y replaces VISE's program files and keeps `vise.ini`, `mods\` and, once
  there, `scripts\` (`Updates.PlayersVise`); Bring over from an older version copies a hand install's own scripts,
  mods, plugins and their settings, and a `vise.ini` that differs (`CarryOver.ViseFiles`).
- larp starts VISE's core itself (its `vise_core_bootstrap`, as VISE's `xinput1_4.dll` proxy would). A proxy put
  beside larp.exe by hand still works and is left to start VISE from `bin\`; the launcher's Off (the default) also
  stops it (`VISE_DISABLE_BOOTSTRAP=1`).
- Without its proxy, VISE's menu cannot hold the pad's D-pad, A, B and X back from the game while it is open.

## DLSS Ray Reconstruction

Off by default. `LARP_UPSCALER=dlss-rr` (or Upscaler: dlss-rr in the F10
menu, or the launcher) makes DLSS Ray Reconstruction do the upscaling in
place of DLSS Super Resolution, through the driver's NGX like DLSS itself.
It needs `nvngx_dlssd.dll` in the DLSS model folder (`LARP_DLSS_PATH`; the
launcher's `dlss` folder) and the title's camera hook. Its guides come from
the title's G-buffer (diffuse albedo, normals with roughness, specular
albedo), decoded by a small compute pass of ours. Where they or the camera
are missing (menus, loading, the first frames) DLSS Super Resolution stands
in; the F10 menu's upscaler line says why. `LARP_DLSS_RR_PRESET`: `default`
(the default), `d`, `e` or `f`.

| Switch | What it does |
|---|---|
| `LARP_RR_HOLD=0` | On by default. Up to 30 frames in a row without guides or camera are evaluated by the running Ray Reconstruction feature on the last decoded guides and camera, so a one-frame gap makes no new feature (a 300 to 570 ms hitch and a history reset each time, #214); a longer gap switches to Super Resolution with a WARN line. The log says `runs on the last guides` (at most each 5 s). |
| `LARP_DLSS_KEEP=0` | On by default. Since 1.3.2 a kept feature is taken again only for exactly the render size it was made for (an upscaler mode changed in game makes a new one). The DLSS feature a context replaces (Super Resolution's or Ray Reconstruction's) is kept, one at most and none on cards under 10 GB, and taken again, its history reset, when the context asks for its kind and sizes again (`a feature kept from before taken again`). Costs that feature's video memory meanwhile; the kept one goes before any new feature is made. |
| `LARP_RR_GBUFFER_BY_SIZE=0` | On by default. The game binds, on some frames, a smaller set of render targets in its G-buffer's formats; the guides come from the newest G-buffer that covers the scene, not the last one bound (which put ray reconstruction off for that frame, #214). The first 8 other sizes are logged (`bound at another size`). |
| `LARP_RR_RT_BLEND=<cap>` | Off unless set (larp-frontier's default; rickestrickster's v1.3.0-rr-release). Caps the history weight of the opaque reflections' temporal resolve (`CS_TemporalResolve2_Opaque_FrameStatistics` `71883e40620a567a`, which runs at GI Ultra alone) in its translation, for Ray Reconstruction to get a less smeared signal: `0.75` about four frames, `0.5` about two, `0` one frame (the history blends replaced by the current value, and the spatial blurs before it, `CS_SpatialFilter_Std` `63381c3250b287fa` and `CS_SpatialFilter` `ff6fdf23ce0b9048`, put on their no-sample mirror path); `1` or unset keeps the game's. Part of the translation, so of the shader cache's key (those three programs translate again). |
| `LARP_RR_SPECULAR=0` | On by default (`0` or `off` turns it off). Hands ray reconstruction the reflections' specular hit distance (`DLSSD.SpecularHitDistance`), so it moves reflections by the reflected scene's motion and not the surface's (less smearing in reflections while the camera moves). Read from the texture the title's reflection trace (`RaytraceVBuffer_RayBinning_ShaderBinning_Mixed` `41d9434155880e8a`, `_WithFar` `6d7fe7745ab9c6d8`) writes at entry 18 of its view table (each traced pixel's hit t, -1 on a miss), converted by a small pass of ours to an R32F texture of the render size (misses: 65504, the sky value NGX asks for). Where the trace was not seen in the last frame, or its texture is not a float format, the parameter is null and ray reconstruction runs as without the switch; the log says which (`LARP_RR_SPECULAR:` lines). Specular motion vectors (`mvec`) are not made. |

Ray reconstruction is given what the title hands its upscaler: the lit scene
after the title's own denoisers. Leaving those out is a separate opt-in, by
the shader hashes `LARP_SKIP_PIPELINES` takes (comma-separated; each skips
always, not only under ray reconstruction, and a skipped pass leaves its
output as it was, so a group may freeze or smear its effect):

| Group | Pass | Hash |
|---|---|---|
| reflections | `CS_SpatialFilterAlpha` | `0b922bb75dab88ed` |
| reflections | `CS_VarianceFilterAlpha` | `5964b734c70b91eb` |
| reflections | `CS_TemporalResolve2_Opaque` | `71883e40620a567a` |
| reflections | `CS_TemporalResolve1_Alpha` | `34992f2b65a789a5` |
| reflections | `CS_TemporalResolve2_Water` | `9a33a94e28209a2f` |
| shadows | `CS_DenoiseShadowMaskLDSPacked` | `0ea6fac38d096770` |
| diffuse | `CS_Primary_SpatialFilter` | `27eda70a9b51b1b7` |
| diffuse | `CS_IrradianceCache_SpatialFilter` | `24da8a76ee9d2bda` |
| diffuse | `CS_ScreenProbes_TemporalResolve` | `34fb51b8a0312e82` |
| diffuse | `CS_ScreenProbes_RadianceSpatialFilter` | `8cb27ccf2d50c606` |
| diffuse | `CS_ScreenProbes_ResponsivenessSpatialFilter` | `51b2cf55e244b3f5` |
| history | `CS_Disocclusion` | `488b12f581b37bfc` |
| history | `CS_UpdateHistory` | `6fad2980c2774c90` |

The hashes are DropItLikeItsHot's (its `rrdenoise` list), seen on its runs.

Feeding ray reconstruction the reflections before the title's filters (the
raw signal routed into each skipped filter's output) is not done: which
table entry of each reflection filter above is its noisy input and which its
output is not known from what the layer sees (the title binds by view
table), and the trace before them runs binned (only some pixels traced per
frame), which ray reconstruction is not made for. What is known: the trace
(`41d9434155880e8a`, `6d7fe7745ab9c6d8`) writes three per-pixel textures at
entries 17, 18 and 19 of one table (a packed hit record, the hit t, packed
flags), the per-material shading reads its V-buffer, and the filters above
follow. A pass recording (`LARP_RECORD=<hash>` on a diagnostics build) of
each filter would show its inputs and outputs.

## Audio at low frame rates

The XMA decoder keeps the title's audio rings full when every core is busy
(DropItLikeItsHot's fix for the crackling at 15-30 fps, ported).
On by default; each switch's `0` turns it off:
`LARP_AUDIO_PRIORITY` (the decoding thread runs time critical in the
"Pro Audio" class), `LARP_AUDIO_BUFFER_MS` (60: PCM decoded ahead of each
ring, refilled at once when the title reads; up to 500), `LARP_XMA_HOLD_MS`
(50: a stream whose input ran dry waits this long for a refill before it
restarts cold; up to 1000) and `LARP_XMA_REFILL` (a voice whose input ran
out plays on when the title refills it), and `LARP_XMA_CARRY` (an XMA
frame that runs past the end of its input buffer is read on into the next
one instead of dropped: a 10 ms click at buffer edges). `LARP_XMA_KEEP_DRY=1`
(off) holds a voice that ran dry in the middle of a frame until it is
refilled. The log's "audio switches" line says what is in effect; "XMA
inputs since the start" counts frames read across and dry spells.
Once a minute the log's "audio, last minute" line says how many XMA voices
are enabled and how many are stuck (input used up, drained, still enabled),
how full the rings are, how many reads found a ring empty, and how long the
decoder's passes take, to show what grows in a long session.
`LARP_XMA_PAD_END=1` (off) keeps an ended voice that the title leaves
enabled going in silence, so the title can finish it.

Two audio options, off by default: `LARP_AUDIO_GAIN=<0.25..4>` (1:
unchanged) scales every voice the layer decodes, peaks above 3/4 of full
scale bent softly instead of clipped (the title mixes the voices itself, so
many loud voices boosted together can still reach full scale), and
`LARP_AUDIO_REVERB=0` takes the title's reverb out (its long convolutions,
the reverb tails, put out silence; the dry sound is unchanged). Since 1.4 a
short convolution (up to 4 blocks of 1024 samples, 85 ms) or a longer one
with at least half its energy in its first block is computed all the same:
the game sends some voices (phone, radio, distant ones) only through such a
filter, and up to 1.4 those lines went silent with the switch (issue #346).
With the switch the audio minute line ends with `reverb off
(LARP_AUDIO_REVERB=0): N convolutions kept ..., M long reverb tails
silenced`, and the first 32 DSP activation lines say `direct_share` and
`reverb_off` (Kept or Silenced) for each.

At the start (and at each change of sound device, eight at most) the log has one `audio: spatial setup` line:
the device's mix format and channel mask, Windows' spatial audio client's static object mask, its most dynamic
objects and first object format, the game's headphones flag and the stereo fallback's force-stereo byte (issue
#352). The format the game asks its own stream for is not seen there. With 0 dynamic objects on 6 or more channels
(5.1 or 7.1 speakers with Spatial sound off) the game mixes stereo; the line then says so, and Dolby Atmos for Home
Theater or DTS:X for Home Theater in Windows' Spatial sound gives surround until a proper fix.
`LARP_AUDIO_REVERB_OVERLAP` (on; `=0` off) adds to each 1024-sample reverb
block the part of the block before's convolution that carries into it; off,
it is dropped as up to 1.2.4 (a jump at every block edge, heard as crackle).
The first DSP activation lines log where the response sits in each
partition's transform (`layout`, `late_share`).

Crackle when many sounds play at once (1.3; Dan's Nerr fork): the console
decodes Opus and computes the reverb on its audio hardware, beside the
title's processors; here they ran on the title's own audio thread, where the reverb's
passes ran late. Four switches, all off by default, for A/B (try
all four together first):
`LARP_APU_WORKERS=1` runs the audio decoder's commands (Opus decoding and
the sample-rate converter) on three threads of ours per connection, a
stream's in their order, the results in the order queued; a dequeue whose
command no thread has begun runs it itself, and one a thread is at waits
for it. `LARP_DSP_THREAD=1` computes the reverb's convolutions on a thread
of ours (the submission copies the input block; the ticket completes when
the output is written; a deactivation waits for the stream's blocks on
their way). `LARP_XMA_POOL=1` keeps XMA voices' sample buffers in a pool
made with the context array and decodes each frame into a buffer the voice
keeps, so the audio threads do not allocate (the samples are the same).
`LARP_XMA_RESCAN=1` takes a voice enabled during a decoding pass into that
pass instead of the next (a voice's first block sooner). With the first two
on, the minute line is followed by "audio decoder workers" (results there,
run by the dequeue, waited for) and "audio DSP thread" (submission to
completion, against a 21.3 ms block) lines; the minute line's Opus and DSP
times on the title's threads should drop.

From larpcity/larp (1.4), two more A/B switches, off by default:
`LARP_AUDIO_LOCK=1` keeps the APU heap's blocks (the title's XMA input
buffers and output rings) in the process's working set, at most 1 GiB in
all, so a long session that has paged much memory out does not make a
burst of new voices wait on those pages (larpcity's crackle that grows over
15-60 minutes; upstream calls it a mitigation not yet shown to stop it).
`LARP_DSP_AVX2=1` runs the reverb's complex multiply-accumulate four bins
at a time with AVX2 and FMA on a processor that has both (the same output
up to float rounding; the log says when the processor lacks them), less
CPU per reverb block with many partitions. On with no switch: a voice's
overlap goes on to its next XMA context at full precision (it was cut to
16 bits, clipping loud voices: a click at each seam), a carry is checked
whole before a decoder takes it, the next-frame scan stops at the 0x7fff
end-of-packet mark, and an Opus drain or flush with no input decodes
nothing (an empty packet made Opus conceal a lost one, a burst at a
voice's end; a null input was refused, losing the tail).

## Textures and culling (DILIH ports)

Two of DropItLikeItsHot's picture fixes, for black textures and objects
flickering in and out. On by default; each switch's `0` turns it off:
`LARP_FILLED_LEVELS` (a placed texture whose read found pages of its finer
levels not there, which read as zeros and show black, is shown from the
first level whose bytes were all there; its slots are made again when that
level changes, and its memory is looked at every 8 frames and read again
once more levels are there) and `LARP_CULL_FIRST` (the title's culling chain
on the card, its depth pyramid, count resets and culls, known by program
name, always waits for its pipelines, also where the title's watchdog is not
fed, and `LARP_SKIP_PIPELINES` never skips it: a cull dropped leaves the
indirect draws with another frame's counts). The log says each switch's
state; "a read found levels without bytes" lines (at powers of two) count
what `LARP_FILLED_LEVELS` did. LOD cross-fades already go through larp's
quad sample mask variants (the title's method 0x470), with no switch.

From SomeRandomGame (1.3), on by default:
`LARP_LEVELS_AFTER_COPY` (`0` turns it off: textures flickered for a frame or two): the level a texture's read found
becomes its views' only when the drain sends the read's copy, a finer level only once that submission has finished on
the card (lists already sent read the heaps when they run); `LARP_SKIP_WATER_RESOLVE=1` (off by default since the 1.3 playtest's water reports): the water
reflections' temporal resolve `CS_TemporalResolve2_Water` (`9a33a94e28209a2f`) is skipped, whose translation drew
bright blue streaks along the shore lines. Off by default, an A/B: `LARP_DSTORAGE_PRIORITY=normal`: the DirectStorage
workers run at normal priority, not below the game's threads (distant textures may come in sooner; below normal, the
default, keeps the game's own threads ahead against stutter).

## BCPack on AVX2 (DILIH port)

DirectStorage's BCPack textures are unpacked with the lanes on AVX2 where
the CPU has it (found at run time; the build still runs on CPUs without
AVX2, which take the scalar lanes). The output is the scalar lanes' byte for
byte (tests on every layout, valid and damaged streams). The log's
"dstorage: BCPack lanes AVX2" (or "scalar") line says which run;
`LARP_BCPACK_SCALAR=1` (read once) forces the scalar lanes. The
"unpack" ms on the "dstorage time per request" line times this step.

## DirectStorage order (DILIH port)

The title retires its DirectStorage batches in order, so within a priority
the workers start the oldest submitted batch first, and in a batch its
costliest reads first (`LARP_DSTORAGE_ORDER`, `oldest` by default; `fair`
shares the workers between the queues as before). `LARP_DSTORAGE_WAKE=one`
makes a submit wake one idle worker per read it adds instead of all of them
(`all` by default: one run with `one` sat at the loading screen). Both are read once; any other value warns once and takes the
default. The log's "dstorage: workers" line says which run.

## Fixes from the earlier DILIH runtime (A/B, 1.3)

Ported from the runtime this project ran on before larp, each off by default behind its own switch (read once at
start); with a switch unset the old path runs as before. Turn one on for an A/B run, compare, then decide.

| Switch | What it does |
|---|---|
| `LARP_CRASH_GUARD=1` | Crash reports: a fault while a thread is already reporting one is said in one line (`while this thread reported a fault: not reported again`) and left to Windows; a first-chance report lists frame 0 and the stack words that point into a module (`?` lines) instead of unwinding (a fault inside ntdll's unwinder made the old report fault again, one report deeper each time, until the stack was gone); a first-chance report names the thread's exception before it. Unhandled-exception reports unwind as before. `crates/larp-loader/src/crash.rs` |
| `LARP_INPUT_HISTORY=<8..4096>` | Controller readings kept per device for the game's next/previous lookups (default 32: about 256 ms with sticks moving, 8 ms polls). A longer frame asks for readings already dropped (`REFERENCE_TOO_OLD` in the input stats) and loses presses; the earlier runtime kept 256. `modules/gameinput.rs` |
| `LARP_KEEP_AWAKE=1` | A power request (display and system) held for the whole run, so the screen does not dim or sleep during pad-only play (pad input is not user input to Windows). The log says `keep awake:`. `crates/larp-hle/src/keepawake.rs` |
| `LARP_HOST_LOAD_UNLOCKED=1` | A System32 library the game's imports need for the first time is loaded with the module cache's lock let go: loading takes Windows' loader lock, and a thread attach or TLS callback looking a function up under that lock deadlocked against it (a hang that cannot exit). `crates/larp-hle/src/host.rs` |
| `LARP_STAGE_PER_WRITER=1` | The prepared image is staged in `.<name>.<pid>.<n>.tmp`, not a shared `<name>.tmp`, so two starts preparing it at once cannot cut each other's bytes short; a failed rename removes the staging file (a start killed between write and rename leaves its own file). `crates/larp-loader/src/windows.rs` |
| `LARP_NET_CLEAR_RESULT=1` | A blocked address lookup (`getaddrinfo`, `GetAddrInfoW`, `GetAddrInfoExA/W`) writes null to the caller's result as Windows' failing lookups do, instead of leaving what the caller had there. `modules/net.rs` |
| `LARP_NAN_EXACT=1` | Translated `v_cmp_*_f32`/`_f16` leave no `fcmp` whose NaN case fast math could drop: ordered compares are the ordered `fcmp` and "no NaN" by the bits, unordered ones the ordered `fcmp` of their sense or "a NaN"; `o`/`u` are the bit tests. `emit/lower/nanexact.rs`; in the shader cache key |
| `LARP_CVT_SATURATE=1` | Translated `v_cvt_i32_f32`, `_u32_`, `_flr_i32_`, `_rpi_i32_` clamp into the integer range first (NaN 0, above the top the largest integer), so no conversion is out of range whatever the driver does. `emit/lower/nanexact.rs`; in the shader cache key |
| `LARP_RT_TMIN_BIAS=1` or `<relative>[,<metres>]` | Host ray queries' t min raised to at least `relative x max(abs(origin)) + metres` over the direction's length, never past t max (`1`: `1e-6,0.002`), after `LARP_RT_TMIN_CLAMP`; against acne on roofs and eaves. Unproven in a run. `emit/lower/tminbias.rs`; in the shader cache key |
| `LARP_AMBIENT_BAND=1` or `<least>,<most>` | The bounce light band (the earlier runtime's AO251 set, which the owner liked: `1` is `0.7,1.5`). Beside the title's traced diffuse light an estimate is made from the frame (the light visible surfaces send out, `CS_CacheScreenSpaceRadiance`, averaged in 64 x 36 cells and gathered at 160 x 90 points by depth); right after `CS_ScreenProbes_TemporalResolve` the traced light is held between `least` and `most` times it (blobs of shade lifted, leaked sparks cut, rooms not black). Sub-switches: `LARP_AMBIENT_SHARE` (the estimate's share, 0.8), `LARP_AMBIENT_CHROMA_SCRUB=1` (acid green, cyan and magenta of empty probes cleared first; on in the owner's set), `LARP_AMBIENT_BAND_VIEWS=light=1/22,depth=0/58,radiance=1/2` (where the images are in the programs' view tables, `slot/entry`; the defaults are the earlier runtime's places, confirmed by a larp log run on 2026-12-08: resolve `34fb51b8a0312e82` light 1/22 R32_UINT and depth 0/58, radiance program `e6d8226a6870f577` 1/2 R11G11B10 at half size). A view that is not what the band needs is said once in a WARN and that dispatch is left as the title wrote it. `crates/larp-gpu/src/ambient.rs` |
| `LARP_AMBIENT_BAND_LOG=1` | With or without the band: for the first three dispatches of each of the two programs, an `ambient band log:` line with the program's hash and every view its tables name (`slot/entry`, `uav` or `srv`, DXGI format number, size), to set `LARP_AMBIENT_BAND_VIEWS` from |
| `LARP_NAN_COUNT=1` | Translated programs count their colour exports and image stores of floats that hold a NaN, per program (two counters each in a buffer of ours at root UAV `u247 space1`, picked by two parts of the program's hash; a program's count is the smaller, so a shared counter does not blame the wrong program); every 5 s a `NaN count` line names the programs with the most NaN stores a frame (hash, stage and the name in its container) and the `LARP_NAN_SCRUB=` value for them. For diagnostics. In the shader cache key. `emit/lower/nancount.rs`, `crates/larp-gpu/src/nancount.rs` |
| `LARP_NAN_SCRUB=<hash or name>[,...]` or `auto` | In the named programs (16 hex digits: a program's hash; else a part of its name; `auto`: `CS_ScreenSpaceBentConesCheckerboard` and `PS_Trail_Static_Geo`, the earlier runtime's two: about 16,800 NaNs a frame from the bent cones pass, dark smudges, and black specks from trail decals), a NaN is stopped where a float operation makes it: a multiply-add gives its addend, other NaN-making operations 0, an image store 0.5. Numbers and infinities are untouched. In the shader cache key. `emit/lower/nancount.rs` |

## Ray-tracing build flags

Off by default (dev, for measuring). `LARP_RT_FAST_TRACE` builds the host's
acceleration structures with `PREFER_FAST_TRACE` in place of the title's
`PREFER_FAST_BUILD`; `ALLOW_UPDATE`, `ALLOW_COMPACTION` and `MINIMIZE_MEMORY`
stay as the title asked, and the prebuild sizes the title is told take the same flags.

| `LARP_RT_FAST_TRACE` | Builds that get `PREFER_FAST_TRACE` |
|---|---|
| `0` (default) | none: the title's flags |
| `1` | top levels, and bottom levels built without `ALLOW_UPDATE` (never refitted) |
| `2` | every build, updates included |
| `3` | as 1, and `PREFER_FAST_BUILD` on bottom levels built with `ALLOW_UPDATE` (PR #272; on the breaking list: ignored unless `LARP_DEV=1`) |
| `4` | `PREFER_FAST_BUILD` on every build (PR #272; on the breaking list: ignored unless `LARP_DEV=1`) |

The mode is logged once; the RT report line of a diagnostics build
(`--features diagnostics`, `LARP_LOG=info,larp_gpu::rt=debug`)
counts the builds it changed a frame.

## Ray-tracing tuning (PR #248 and #282, test switches, 1.3)

sov87's tuning of the game's reflection and global illumination (GI) settings, in PR #282's form (Ultra RT 2.0).
Not in the launcher. Since 1.4 the GI Ultra guard (`LARP_RT_Q3_NAN_GUARD`, as in larp-frontier) is on by default
(`rt_clarity = crisp` was 1.4's default too; off since 1.4.1, a choice in the launcher and F10, owner), the rest off; with `rt_clarity = off`, the guard `=0` and none of the others set
larp places no hook and writes nothing. Each is read
at the start (the hooks are placed only then); `rt_clarity` can then be changed in F10. Every game address is
checked against the game's own value at its first reflection reset, and a group that differs is left alone with
a warning (the clarity presets as strictly as larp-frontier: any of the reflection, GI, local shadow or High row
values differing and none of them is written; the reset-written denoiser switch, caps and passes are checked after
each reset as well); F10's line says what is verified and how often the frame put clarity values back.

With the hooks placed the log shows what each GI tier sets (no switch, nothing written): at the first reflection
reset one line per row of the game's RT quality table, `rt tiers: row N (low|medium|high|ultra): probe spacing ..,
probes mult .., probe scale .., ssr steps .., rough [..], rough [..], remap [..] x3, atlas .., other words +0xNN=..`
(the row as the build has it, before larp writes anything), and after each reflection reset that changes the GI
tier `rt tiers: GI tier N (name) applied: probe spacing N px; screen probes weight .. hysteresis ..; radiance cache
hysteresis ../../.., update <iterations>x<batch>; reflections denoiser .., sample cap ../.., spatial passes ..,
upscale .. (0 full-res, 1 half-res), ramp .., min blend .., range ../../../..; rt_clarity <mode>` (what is in
effect, larp's clarity mode included).

| Setting or switch | Default | What it does |
|---|---|---|
| `rt_clarity = crisp` (`LARP_RT_CLARITY=crisp`) | off since 1.4.1 (1.4's default); `off` is the game's own | Reflection and GI denoisers: shorter history (min alpha 2x, blend alpha 0.15, ramp 3), a two-pass reflection filter, 1.5x reflection range, GI probe hysteresis 0.94, GI probe updates 1x12 (the game's 1x8). For DLSS and DLSS Ray Reconstruction alike. Written again at each frame wherever a value differs from crisp's, whatever the game's time of day, weather or a scene put there (as larp-frontier; in 1.3 only where the game had put its own stock value back, so a scene that wrote 0.0 ended crisp in the world, #330); each value is made from the game's stock value (2x, 1.5x of stock), never from the live one, so nothing compounds. A log line a minute counts the rewrites by field with what the game had written (`rt clarity: rewrote min_alpha[0] 3412x (game wrote 0), ...`), and for the first five minutes a line gives the live GI values (`rt clarity: live GI screen probes hysteresis .. weight .., radiance cache hysteresis ../../.., update IxB`). |
| `rt_clarity = gi` (`LARP_RT_CLARITY=gi`) | off | crisp's GI part alone: GI screen probe weight 5 and hysteresis 0.94, radiance cache hysteresis 0.94/0.90/0.90, GI probe updates 1x12. The reflections stay the game's own (from crisp they are put back). A clean A/B of GI history against the reflection changes (#330's indoor smear: if the trail behind people shortens from seconds to under a second it is GI history). |
| `rt_clarity = max` (`LARP_RT_CLARITY=max`) | off | larp-frontier's `max` (1.x's high-end values): one reflection filter pass, sample cap 1, ramp 2, blend alpha 0.25, min alpha 3x, 3x reflection range; GI probe hysteresis 0.86 and weight 3.5, radiance cache hysteresis 0.90/0.82/0.85, GI updates 3x24 (nine times the game's 1x8); lamp shadow blends 0.88/0.35/0.82 (the game's 1.0/0.25/0.75). For fast cards. |
| `rt_clarity = raw` (`rr_passthrough`, `rr`) | off | As crisp but the game's reflection denoiser and its filter passes off (sample cap 1, ramp 1.5, blend alpha 0.30, min alpha 4x): one sample straight to DLSS Ray Reconstruction. Only while Ray Reconstruction runs (checked each frame); without it crisp's values, said once in the log. |
| `rt_clarity = auto` | off | larp-frontier's rule: raw while DLSS Ray Reconstruction runs, else crisp, following it each frame. |
| `gi_high_plus = on` (`LARP_GI_HIGH_PLUS=1`) | off | GI High with two of Ultra's upgrades: screen-space reflection march 24 -> 32 steps, GI probe atlas 16 -> 32. High's roughness cutoff stays (PR #248's form raised it: bright 16 x 16 squares on glossy car paint). Only with GI at High. |
| `LARP_RT_Q3_NAN_GUARD=0` | on (since 1.4) | The GI Ultra guard; `=0` turns it off (for testing; `LARP_GI_ULTRA_PROBES` turns it back on). Every part acts at GI Ultra alone (F10's global illumination = ultra): Ultra's five `[1, 1, 1, 1]` vectors made finite before the game divides by them (and their live copies); Ultra's reflections on the game's full-resolution path (upscale switch 0 while GI is Ultra, 1 below: no 8 x 8 dot grid); eight Ultra reflection and GI programs' indirect dispatches split (only while GI is Ultra); aliased reflection tile pointers cleared before the game frees them (no double free at a frame reset or exit). If that last hook cannot be placed the whole guard stays off. Below Ultra it writes only the Ultra row's five vectors, which only Ultra reads. On, the hooks are placed in every run, so `rt_clarity` changes live without a restart. |
| `LARP_GI_BATCH=16` / `24` / `<iterations>x<batch>` | off (the game's 1x8) | The GI radiance cache's update rate set apart from its history: more cache samples per update at the same lag. `16` is 1x16, `24` 1x24, `3x24` frontier's `max` rate; iterations 1 to 3, batch 8 to 24, anything else refused with a warning. Over any `rt_clarity` mode's own rate (crisp's 1x12), keeping that mode's hysteresis (the game's 0.995/0.95/0.95 with clarity off). |
| `LARP_GI_ULTRA_PROBES=32\|16\|8` | off (Ultra's own 8 px) | GI Ultra's screen probe spacing apart from its full-resolution reflections: `32` High's spacing, `16` four times High's probes, `8` Ultra's own (sixteen times High's). Turns on `LARP_RT_Q3_NAN_GUARD`. |

What larp-frontier calls experimental ray tracing (off by default there too) is here as two separate switches, both off:
High's 32 march steps and 32 probe atlas are `gi_high_plus` (the same two values, High's roughness cutoff kept), and
GI Ultra's decoupled probes at 32 px (32 / 4 / 2.0) are `LARP_GI_ULTRA_PROBES=32`. Frontier's full-res Ultra also
writes the Ultra row's two sample caps and spatial passes (2 / 2 / 2 under crisp); here `rt_clarity` writes the same
values into the reflection settings the reset copies them to, at every tier. Neither `rt_clarity = crisp` (the
default) nor any other preset turns on either switch, and GI Ultra is not held at High.

Not here yet: passing a single denoise pass through (reflections' SVGF, variance and history passes, the sun shadow
mask denoiser, the GI probe filters) so Ray Reconstruction gets the raw signal. Each needs its noisy input copied to
its output, which needs recordings of the passes' bindings first; `rt_clarity = raw` only turns the reflection
denoiser's own switch off.

## Narrow ray-tracing barriers (A/B)

`LARP_RT_NARROW_BARRIERS=1` (off by default): the ray-tracing structure copies and the instance arrays wait on the
buffers they wrote alone (UAV barriers on those resources) instead of on every unordered-access write before them.
Less card idle inside the structure builds where other compute work is in flight. From CNF's larp 2026-12-07 by way
of cuddlyblanket/larp-frontier (bdbfdeb50; on by default there), `crates/larp-gpu/src/rt.rs` `uav_barrier_for`.
Since 1.3 (PR #272, sozialamt) the barrier after a call's builds is narrowed the same way: on what the builds wrote
alone (the scratch, the destinations, the positions pool, the post-build buffer).
The instance-table pass keeps the full barrier either way: the title's own compute writes to the instance buffer it
reads must land first (funk-larp 13fdf3c31).

## GIMZZY ports (dev switches, 1.2.3)

From GIMZZY's larp fork v3.0.0 (GPL-3.0-or-later). All off by default; each is read once and logged when set.

| Switch | What it does |
|---|---|
| `LARP_RT_STRUCT_CACHE=report\|verify\|1` | Bottom-level ray-tracing structures the title rehydrates (loads prebuilt) are keyed by their inputs (build flags, geometry descriptions, transforms, sampled vertex and index bytes; addresses left out). `1`: a rehydrate whose inputs were built before maps the kept structure instead of building it again on the card. `report`: counts what `1` would reuse; `verify`: also hashes the buffers in full and counts keys that matched different inputs (must be 0). A line per frame line. `LARP_RT_STRUCT_CACHE_MB` (default 64) bounds what is kept, `LARP_RT_STRUCT_CACHE_SECS` (default 30) ages entries out; with no room left the whole cache is let go first. |
| `LARP_SLFG_CAMERA`, `LARP_SLFG_DILATED`, `LARP_SLFG_JITTERED` (`0`/`1`) | DLSS frame generation's "camera motion included", "motion vectors dilated" and "motion vectors jittered" set by hand, for both backends (NGX and Streamline); unset: 1, 0 and the upscaler's own jitter flag, as before. For trying ghosting, smearing or dark flicker in generated frames without a rebuild. |
| `LARP_CARD_WAIT=report\|1` | The release build's endless waits for the card are timed (a line a minute when any were over 100 ms). `1`: waited in 1 s slices; a removed device ends the wait, and past `LARP_CARD_WAIT_BOUND_S` (default 30, 0 = none) the run ends with an error instead of hanging. |
| `LARP_INTERP_HIGH_HALF=0\|report\|1` | On (`1`) by default since 1.3; `0` for the old translation. 16-bit pixel interpolation (`v_interp_p2_f16`) written into the register half its op_sel names, with its clamp and output modifier (Darner's fix, see CREDITS.md: a packed f16 interpolant's high half was never written, so smoke, fire and vortices could draw as solid rectangles). `report`: counts only, a line every 20 s. Part of the shader cache key: the first run with it set translates every shader again. |
| `LARP_F16_NATIVE=1` | 16-bit float results narrowed by a shorter instruction sequence that gives the same bits as today's emulation for every input (tests prove it over every half and a sample of floats). Fewer shader instructions; no picture change. Part of the shader cache key. |
| `LARP_CARD_RESERVE_MB=<1-4096>` | The texture heaps' free-space reserve near the card memory target in MB, in place of a sixteenth of the budget. |

## Safe settings

The game never runs on a setting known to break it, or on one that makes no sense (owner, 2026-12-07),
whatever `settings.ini`, the F10 menu, the launcher, the game's own graphics menu, a `LARP_*` variable or
a `larp run` option asks. The nearest safe or sensible value runs instead and the log says so once:
`settings: <key> <asked> is not allowed (breaks <what>); using <safe>` or
`settings: <key> <asked> makes no sense (<why>); using <value>`. A setting never stops the game from starting.

**Known to break the game** (held at every entry point):

| Setting or switch | Bad value | What it breaks | Evidence | Now |
|---|---|---|---|---|
| `LARP_NVIDIA_SHADOW_REPLACE` | `1` | 16 x 16 shadow blocks above Low soft and lamp shadows (#180); NVIDIA 616.x drivers run out of memory compiling it | 6049d96b2, gamingwithhomie/larp #249 | ignored unless `LARP_DEV=1` |
| `LARP_AMD_GLASS_PREPASS` | `1` | AMD cards: amdxc64 crashes compiling the breakable-glass prepass | c4d9f9c4f | ignored unless `LARP_DEV=1` |
| `LARP_NO_SCREEN_GRADIENT` (the launcher's Screen gradient Off) | `1` | the sky: blocks around the sun for some players | #203 | ignored unless `LARP_DEV=1`; the launcher row is held On |
| `LARP_SHIFT_CLAMP`, `LARP_CLAMP_RANGE` (perf/shader-overhead, not in 1.2.4) | on | the card: device removed at load | runs PERF-SO-arm1, PERF-SO-arm2 | ignored unless `LARP_DEV=1` |
| `LARP_RT_FAST_TRACE` | `3`, `4` | reflections: PREFER_FAST_BUILD on bottom levels gives possibly blocky reflections | BLAS FAST_BUILD, run AO177 | ignored unless `LARP_DEV=1` |

**For developers:** `LARP_DEV=1` (the launcher: `DEV=1` in Advanced → Further switches) turns every guard off,
for testing a fix; not for normal play. The switches above take effect, and F10 shows every row, the experimental
ones too. The log says
`LARP_DEV=1: every settings guard is off (developer override)` at the start and
`LARP_DEV=1: <key>=<value> allowed (normally refused: breaks <what>)` once for each value or switch it let
through; F10's header shows `(dev mode: settings unlocked)` after the version, and F10 shows every row (a
player's run hides the ones it cannot change: see The F10 menu). Without `LARP_DEV=1` the switches above are taken out of the environment at the
start, so nothing reads them. (The "makes no sense" fixes, such as DLSS on a card without it or a value
that is not a choice, stay on.)

**Console defaults** (1.3): the ray-tracing and shadow settings once held here (`global_illumination_quality`,
`bvh_quality`, `rt_directional_shadows`, `rt_local_shadows`, `rt_lod_light_shadows`, `rt_dynamic_shadows`,
`shadow_soft_shadows`) take any value of the game's list, in `settings.ini`, F10 and the launcher, but sun and lamp
shadows: a player's run holds those two at Low (1.3.1; `HELD_BACK`), a developer's (`LARP_DEV=1`) takes any. Left at
`default` the game's own for the console chosen runs (`--console series-s|series-x`), but for larp's own default:
soft shadows Low (1.3 to 1.4, and again from 1.4.1). The
ray-tracing structures follow the console's own value (1.4: Low on Series S, High on Series X; 1.3 to 1.3.3 held them
at Low). F10 marks a value that is
neither larp's default nor Series S's or Series X's beside it: `non-console`, or `known issue` (lamp shadows above
Low, #244; global illumination Ultra, PR #248; sun shadows above Low: hair casts no
shadow in the sun); the row's description names the issue. Where the two consoles' defaults differ (the
structures) F10 and the launcher tag each console's value: `low (Series S)`, `high (Series X)`. Picking such a value asks first, in F10 (A applies, B keeps the old value; once
a setting a session, again for another known issue) and in the launcher (OK or Cancel, Cancel the default);
settings.ini asks nothing. At the start the log names larp's defaults put in and every marked value:
`settings       console defaults of Xbox Series X; larp's defaults: shadow_soft_shadows=low; values
neither console runs: rt_local_shadows=medium (known issue #244: black 16 x 16 blocks in lamp shadows)` (or `none`).
The table is `larp_game::settings::CONSOLE_DEFAULTS` (the launcher's copy, `launcher/RenderMarks.cs`, is tested
against it); a run whose game gives another value than its console's warns once.

| Setting | Series S | Series X | larp default | Known issue |
|---|---|---|---|---|
| `global_illumination_quality` | Medium | Medium | the console's | Ultra: 8 x 8 grid on cars and glass (PR #248) |
| `bvh_quality` | Low | High | the console's | |
| `rt_directional_shadows` | Low | Low | the console's | above Low: hair casts no shadow in the sun |
| `rt_local_shadows` | Low | Low | the console's | above Low: black 16 x 16 blocks in lamp shadows (#244) |
| `rt_lod_light_shadows` | off | off | the console's | |
| `rt_dynamic_shadows` | on | on | the console's | |
| `shadow_soft_shadows` | High | High | **Low** | |

**Values that make no sense:**
- A `settings.ini` value that is not one of the option's (a typo, a number not listed, garbage) runs as default.
- `LARP_UPSCALER_SCALE` and `LARP_TAA_SCALE` (0.33 to 1), `LARP_FRAME_RATE` (30 to 300), `LARP_SHARPENING` (0 to 1) and
  `LARP_EXPOSURE` (-2 to 2) are held to their range; no number, or zero or less for a scale or a rate, is not used.
- `larp run --card-budget` / `--stream-budget`: 0 is none (the default), under 1536 MB is raised to 1536 MB
  (the least the title's streaming takes, larpcity/larp #2136); a card budget above what the system gives the game
  on the card is the system's; a stream budget above the card's own memory is the card's.

**Settings that contradict each other** (larp.exe and the launcher alike):
- Frame generation with the upscaler off runs (1.3): the game's own anti-aliasing gives it its inputs.
- Ray Reconstruction with another upscaler than DLSS: off (the launcher's row).
- A frame generator chosen with frame generation off, an upscaler quality with the upscaler off, a render scale
  (upscaler off) with DLSS or FSR: kept, said once or greyed out in F10 (they change nothing).

**What the card does not have:**
- DLSS or DLSS Ray Reconstruction on a card without them (AMD, Intel, GeForce GTX): FSR.
- DLSS or Skodar frame generation on a card that is not NVIDIA's: the automatic generator (FSR, or MVFG as
  chosen).
- **Every NVIDIA card gets frame generation:** DLSS frame generation (larp's own) runs where NGX says it is there:
  RTX 40/50 cards, and RTX 20/30 cards with the MFG Unlocker loaded (then at most 2x). Skodar runs where Streamline
  takes the card (RTX 40/50; it refuses RTX 20/30 with the unlocker too, #247). DLSS or Skodar chosen where it is not
  there gives the Automatic generator's (DLSS where NGX offers it, else FSR), with one log line (`frame generation:
  Skodar is not there on this card (...); DLSS generates in its place`). On an RTX 20/30 card without the unlocker
  DLSS (and Ray Reconstruction) still upscales and FSR generates the frames; on a GeForce GTX card FSR upscales and
  generates. Where NGX does not answer larp goes by the card's PCI device id (RTX: Turing TU10x and later, without
  the GTX 16 / MX chips TU116 and TU117; RTX 40/50: 0x2680-0x2FFF). F10 offers DLSS where NGX says it is there,
  Skodar where Streamline took the card or it is an RTX 40/50 one, and RTX 40: DLSS 3x and 4x on RTX 40 cards alone.
  The launcher keeps the generator chosen on any RTX card and says in the list, by the card's name and the MFG
  Unlocker's DLL, what it gives there ("needs the MFG Unlocker on this card"); `LARP_PRETEND_GPU=pascal` tries the
  GTX path on a newer card.
- Reflex on a card without it: off. HDR with Windows' display in SDR: SDR. `LARP_VRS=1` without variable rate
  shading tier 2: off. `LARP_RT_POSITION_FETCH=1` where the runtime, shader model or RT tier lacks it: off.
- The F10 menu does not offer what the card cannot run; the launcher puts such rows right before Play and says what
  it changed.

## Memory and the submit path (1.2)

- `LARP_PLACED_PADDING=0`: keep the unused padding words of the title's placed texture views (before 1.2).
  By default they are cleared, so views that differ only there share one shape; otherwise the 4M shape
  numbers ran out after 15-30 minutes and every later view became a table entry (memory grew, frames and
  audio stalled).
- `LARP_PLACED_REMAKE=0`: make a placed texture view's slot only when its record changed (before 1.3). By
  default the game's create always makes it, so a texture placed where one of the same shape was shows itself,
  not the old one or black squares.
- `LARP_DRIVER_CACHE_TRIM=0`: leave NVIDIA's driver shader cache views in the working set (by default they
  are taken out at start and at each minute for the whole session). `LARP_DRIVER_CACHE_PRESSURE_MB=<MB>`
  (default `0`, off since 1.2.2; 1.2 used 3072): under that much available RAM the views are taken out again
  at each look.
- `LARP_KEPT_SWEEP=1` (off; 1.2.4): once a second, view-heap slots the title never wrote again after it released
  their buffer let go of it, so the card gets that memory back (larpcity/larp PR #905 by Lakanya, via
  TrinityForever15's larp-rdna2). Only constant and buffer slots.
- `LARP_LIST_KEEP_KB=<KiB>` (default 64): what each host list's containers keep across a reset (256 before 1.2).
- `LARP_MEMORY_LINE=1`: the "memory, last minute" line (off by default since 1.2.2; on in 1.2) (process memory by kind, the layer's own heap and its
  blocks of 16 MB and more, the views' table and shapes).
- `LARP_SUBMIT_TIMES=1`: per-frame lines of where the title's submit thread spends its time (measuring only).
- `LARP_PREP_TIMES=1` (off; measuring only): a line every 30 s (`submit-time preparing (LARP_PREP_TIMES)`) that splits
  the frame line's "preparing" by stage of a submission (steps, preludes, flushes, snapshots, the texture and copy-queue
  sends, the copies in the card's memory) and the lists' steps by kind (title buffer copies, fills by what made them,
  refreshes gathered, shader writes declared, host work), in ms, steps and MB a frame over the frames of those 30 s;
  then what was done at the lists' close on the recording threads instead (moved off the submitting thread).
- `LARP_PREP_AT_CLOSE=1` (off): more of a submission's preparing is done at each list's close, on the thread that
  recorded it, instead of on the submitting thread: the fills of root constant views and of texture copies' source
  footprints whose bytes come from the transient pool (as table constant views' fills always are), the fills of the
  blocks a list handed out to the game, and rectangles' vertices expanded from the transient pool. Steps that depend on the order of submissions (title buffer copies,
  refreshes of the host copies, shader writes declared, work that may write title memory) stay where they are.
  `LARP_PREP_TIMES=1` shows the ms a frame moved.
- `LARP_COPY_SCATTER=1|2` (off): the fed heap's small copies are sent as compute dispatches instead of
  thousands of `CopyBufferRegion` calls (`1` turns the copy queue into a compute queue, `2` adds its own compute
  queue); `LARP_COPY_SCATTER_MAX=<bytes>` keeps larger pieces on the copy engine.
- `LARP_OPEN_SEND_ONCE=1` (off): a buffer object that lists used while the game still held it open for writing
  goes up once per submission instead of once per list, and not at all when the game closed it since (its close
  sent it already). The "whole-buffer uploads a frame" line (every 5 s) shows the bytes saved.
- `LARP_SUBMIT_SPLIT=<N>` (off): the title's lists of one submission go to the card N at a time.
- `LARP_SEND_AS_PREPARED=1|report` (off): as `LARP_SUBMIT_SPLIT`, but cut only where the earlier groups are
  closed against the later ones (no later step writes what an earlier list reads, or reads what it writes), in
  up to `LARP_SEND_AS_PREPARED_PARTS` groups (2-8, default 3) by weight; `report` plans and times the cuts
  without changing anything. A line every 5 s; its `must be zero` counters must stay 0. Takes the place of
  `LARP_SUBMIT_SPLIT` when on.
- `LARP_UPSCALER_RESET_MS=<ms>` (off by default; at least 100): the upscaler's history (DLSS and FSR) is reset every
  `<ms>` milliseconds, a player's water fix: artifacts building up over water clear at each reset, but the whole world
  flickers at each one. `LARP_WATER_MASK` takes its place.
- `LARP_WATER_MASK=0` (on by default): DLSS no longer gets the game's reactive mask. On, DLSS (and Ray Reconstruction) is
  handed the mask the game makes for its upscaler, where the picture must not lean on its history (water and other
  transparent or moving surfaces), as `DLSS.Input.Bias.Current.Color.Mask`: per pixel, against the blue outline that
  built up along everything in front of water (#270). FSR always got it. The masks the game names are logged once
  (`upscaler: the masks the title's first dispatch names`).
- `upscaler_auto_exposure = off|on` (settings.ini, F10's Upscaling page, the launcher's Upscaling page: Upscaler auto
  exposure; `LARP_UPSCALER_AUTO_EXPOSURE=1|0`, which wins over the file; off by default since 1.3, a setting since
  RC4.1): on, DLSS, Ray Reconstruction and FSR find the exposure themselves where the title asks, as before 1.3. Off,
  they use the title's exposure (texture, or its pre-exposure): the upscaler's own auto exposure made the picture dim
  and brighten at night. Read once, at the upscaler's first frame: a change is taken at the next start
  (`crates/larp-gpu/src/dlss.rs` `upscaler_auto_exposure`). `LARP_FSR_AUTO_EXPOSURE=0/1` still decides FSR on its own.
- `LARP_SUBMIT_AHEAD=0` (on by default since the 1.3 playtest; `=0` turns it off): the title's queue calls (`ExecuteCommandLists`, and a queue's `Signal`
  and `Wait` made while calls are still to run) run in their order on a thread of the layer's own
  (`larp-submit-ahead`); the title's `ExecuteCommandLists` returns once its lists' host sides are taken (preparing
  the submissions leaves the title's thread). The title's thread waits for the calls made so far at
  its present, a queue's last release or suspend, and a blocking fence wait with no event. Not with
  `LARP_GPU_TIMING` or `LARP_SEND_AS_PREPARED=1`. A line every 5 s (`submit ahead (LARP_SUBMIT_AHEAD) ...`): the
  title's time taking the lists, its waits by place, the thread's time and how long a call waited for it. Watch for
  flicker or stale objects (what a submission reads of the game's memory is read a little after its call).
  `LARP_SUBMIT_AHEAD_MERGE=1` (with it): calls on one queue still waiting for the thread, one right behind the
  other with nothing between and no list cut at a wait, go to the card as one submission (at most 64 lists).
  With `LARP_CARD_TIMES=1` a line every 5 s says the card's idle between lists by part (`card idle between lists
  ...`): before the title's call, while the layer prepares it, inside a submission, sent and not begun.
- `LARP_SCOPED_COPY_BARRIER=1` (off): the waits before and after buffer copies on the card name the buffer
  stages (shading, copy, index input, indirect arguments, UAV clears, ray tracing) instead of everything, so
  render target and depth work is not drained. Texture copies keep the full wait.
- `LARP_BARRIER_DEDUP=1` (off): repeated global barriers of one title barrier call recorded once.
- `LARP_DENORMALS=flush` (off): title threads and the XMA decoder run with denormal floats flushed to zero
  (MXCSR FTZ and DAZ), as on the console.
- `LARP_HEAPFEED_SHARDS=<n>` (off; 2-16; 1.2.4): the fed graphics heap's announcements (the title's cache
  write-backs and draw records) queue their copies under n locks, one per 64 KiB stripe of the heap (stripe number
  modulo n), instead of one lock every title thread waits for. The copies of any one byte keep their order, so the card buffer ends the same; a large announcement
  is cut at stripe edges into more copies. Not with `LARP_HEAP_CHECK=1`.
- `LARP_INFLATE=fast` (off; 1.2.4): DirectStorage's zlib streams inflated by libdeflate in one call into the
  destination, instead of zlib-rs. Same bytes, and
  the same failure for a damaged, short or too large stream.
- `LARP_BIND_FAST=1` (off; 1.2.4): a bind that goes back to a pipeline its list already had skips telling the list the
  pipeline's name and keeping it and its root signature again (each was a lock and a search, at every change of
  pipeline). What the list ends up with is the same.
- `LARP_OWNED_LOCKFREE=1` (off; 1.3): the checks whether title memory is the card's (alias pools, taken buffers),
  asked on draws, copies and reads, answer the common cases from a seqlock'd count and bounding box with no lock
  (DelusionFix 470320b4d, DelusionalWizard).
- `LARP_HEAP_RANGES_LOCKFREE=1` (off; 1.3): the write-combined, GPU-coherent and committed heap range checks read
  their ranges with no lock (DelusionFix 72d090b27).
- `LARP_KEPT_LIST_SWEEP=1` (off; 1.3): the descriptor stage's kept-view sweep walks a list of the entries that hold a
  view instead of every entry of every page (GIMZZY).
- `LARP_FILES_BUFFERED=1` (off; 1.3): the title's opens for reading (`CreateFileW`, `CreateFileA`, `CreateFile2`;
  read access, no write access) lose `FILE_FLAG_NO_BUFFERING` and gain `FILE_FLAG_SEQUENTIAL_SCAN` (unless
  `FILE_FLAG_RANDOM_ACCESS`), so their reads go through the file cache. DirectStorage's opens keep their flags. The
  first uncached read open is logged either way (`files: the title opens files for reading with
  FILE_FLAG_NO_BUFFERING`); no such line means the switch changes nothing (larp-frontier RC6, from GIMZZY larp V4).
- `LARP_HITCH_MS=<ms>` (default 50, a long frame; `0` off; 1.3): a gap of that long with no picture shown is said in
  the log (`hitch: no present for this long ...`, with `ms`, `frame`, `hitch`) with what the layer noted meanwhile:
  pipeline waits of 20 ms or more, DLSS / Ray Reconstruction / frame generation features made, a DLSS feature reused,
  the title's upscaler context remade (larp-frontier RC1). With no hitch a present costs one compare. At most 5
  such lines a second; the rest of that second are one line when it ends (`hitch: ... and N more over 50 ms in the
  last 1 s, longest M ms`, with `folded`, `longest_ms`).
- `LARP_COPY_MEMO=1` (off; from gamingwithhomie/larp v1.2.0, #1291): each command list remembers its last 64
  shadow-copy lookups while it binds, cleared at list close or reset, a new stage sequence or a new frame. It is
  a descriptor-path lookup cache and does not touch `LARP_COPY_SCATTER`'s copies; the two can be on together.
- `LARP_FED_LEAD=0` (on by default; 1.3): the fed graphics heap's copy lies 15 lines of 64 KiB into its host heap, so
- `LARP_PLANE_FILTER=0` (on by default; 1.3): a present plane larger than the window's picture (the 4K interface
  plane at 1440p, 1.5 texels a pixel) is averaged over each pixel's footprint with four bilinear taps, not sampled
  with one (`planes` `fetch`). 2:1 (1080p) and 1:1 draw as before. `0`: one tap, as in 1.2.4.
- `LARP_FED_LEAD=0` (on by default; 1.3): the fed graphics heap's copy lies 15 lines of 64 KiB into its host heap, so
  a typed buffer view in its first lines that is not on an element is made on a buffer placed before the copy instead
  of being left null (`crate::fedlead`; NoneNameDev/SomeRandomGame). `0`: the copy at the heap's start, as before.
- `LARP_SUBMIT_LEAN=1` (off; 1.3): `card_before` finds each copy's declared ranges by a map instead of a search of
  those gathered so far (one per range). Same ranges, same order (SomeRandomGame).
- `LARP_HEAPFEED_COALESCE=1` (off; 1.3): a fed heap upload that follows the last one queued in both the card buffer
  and its upload arena grows that copy instead of cutting a piece and queuing a copy of its own, and an announcement
  that meets none of the card's own ranges takes no vector (fewer `CopyBufferRegion` calls; SomeRandomGame). Not with
  `LARP_HEAPFEED_SHARDS`, whose lanes queue their own.
- `LARP_PICKS_SAME=1` (off; 1.3): the pass over buffer views picked by index leaves a slot whose entry, watched range
  and copy span came out as before in place instead of taking it out of its maps and putting it back (SomeRandomGame).
- `LARP_WATCH_INDEX=1` (off; 1.3): the same pass finds the slots whose watched range of title memory a copy change
  since the last pass meets in an index of the ranges kept in order by where they begin (the few over 1 MiB are still
  asked each), instead of asking all of them (some 70,000 to 85,000 ranges for about twenty changes a pass). The same
  slots are looked at again; only the finding changes. The pass's first look, and one after more changes or releases
  than their logs keep, still takes every slot. Works with `LARP_VIEW_PASS_AHEAD` (the pass ahead is the same pass)
  and `LARP_PICKS_SAME`. Log at start: `perf: watched ranges of the heap buffer pass looked up in an index`. CPU only:
  the pass's thread.
- `LARP_DXIL_OPT=1` (off; 1.3): two more clean-up passes of the translator, pass bits 256 (arithmetic made only of
  values from outside a loop moved to the block that enters it; no memory read and no division moves) and 512 (`x-x`,
  `x^x`, constants of the same operation in a row, a select tested again). Part of the shader cache's key: turning it
  on translates every shader again (SomeRandomGame f15bdec).
- `LARP_SWEEP_BEHIND=1` (off; 1.3): with the present sent ahead, the sweep of idle host copies runs with flights in
  the air instead of settling every flight every 5 s for it (a long frame each time). What it lets go of is named by
  no list or slot and is retired behind the running submissions (SomeRandomGame 8dbf8b5).
- `LARP_RELAY_PRIORITY=1` (off; 1.3): the thread that lands flights and frame generation's pacer run above normal
  priority (SomeRandomGame).
- `LARP_PRECISE_WAIT=1` (off; 1.3): the title's frame waits and frame generation's pacer sleep to 1.5 ms before
  their time, then yield and spin (the pacer with its lock let go). Costs a core for up to 1.5 ms a wait
  (SomeRandomGame).
- `LARP_FG_PRESENT_QUEUE=1` (off by default, restart required): request a separate presentation queue
  and offer 5x or 6x on a native NGX DLSS generator when the RTX 50 card, driver and model report
  the rate. Select DLSS and the rate in F10, or set `LARP_FRAME_GENERATOR=dlss`,
  `LARP_FG_BACKEND=ngx` and `LARP_FRAME_GENERATION=5x` or `6x` before launch.
  Check for `FG: dedicated presentation queue ready` in the log. At these rates the queue waits for
  the generated pictures, then schedules them before the real frame. A late wake shortens the remaining
  intervals or skips stale pictures. A queue creation failure logs a warning and leaves the graphics
  queue in charge. Extra picture sets and swap chain buffers use additional video memory. Other
  generators and the existing memory limits keep their rate caps. Remove the variable and restart
  to restore the original queue and rates.
- `LARP_FG_PACE_SMOOTH=1` (off; 1.3): frame generation's step is 3/4 the last one and 1/4 the newest frame, each held
  to 8-67 ms (default: half and half, 4-100 ms), and the frame time given to FSR held to 4-100 ms (SomeRandomGame).
- `LARP_FUSED_COMPOSITE=1` (off; 1.3): where the base plane is stretched (not copied whole: not at 1440p native) and
  one interface plane goes over it, both in one draw, with no HDR output, no letterbox and no 16:9 place of the
  interface's own (`planes::fused`; SomeRandomGame). Saves a full-screen pass on the card.
- `LARP_STAGED_FENCE=1` (off; 1.3): an ended staged view's slot (and a set's slots) go back, and their resources go,
  only once the submissions running then have finished, on top of the order of lists, which already waits for every
  list that may name them to have run. For a test where textures go missing (SomeRandomGame).
- `LARP_PAGE_SENDS=1` (off; 1.3): a buffer object's close after the one that sent it whole sends only its 4 KiB pages
  whose 256-bit fingerprint changed, one copy per run of them, into their place in the card's copy; the pages are read
  and compared under the copy's own lock, not the lock every upload takes. Only objects still of the CPU-written class
  (a shader write or a title copy into one sends it whole from then on); whole at the first close, when three quarters
  or more changed, and in diagnostics builds. The 5 s line `LARP_PAGE_SENDS a frame` counts it (luannzin's
  port-gellhorn 0.8.4; molodayamama, larpcity #3900).
- `LARP_CELL_CACHE=1` (off; 1.3): the added recording threads find a texture record's queue-slot cells and a shadow
  map's view in a per-thread cache (2048 and 512 slots), then in 64 locked maps, instead of one lock for all
  (`apps/larp/src/subrender.rs`; DriifterSelf, larpcity #2697).
- `LARP_LAZY_TOUCH=1` (off; 1.3): a submission sent ahead works out what its lists touch, for the other host queue's
  order, only if that queue has flights in the air or when it first asks; the shaders' declared ranges are gathered
  once, by a map (ExzoTikStyle, larpcity #1447). The same waits either way.
- `LARP_PLAY_COMPILERS=<n>` (off; 1.3): once the world is in (a frame of 500 draws or more, after the
  menu's hold), at most `n` pipeline workers compile at once, a third tier after the menu's and the loading's.
  `LARP_PRELOAD_THREADS` still sets those two (larping-clanker, larpcity #3740).
- `LARP_OVERLAY_THREAD=1` (off; 1.3): the performance panel and the top panels (the pipelines' progress, notices) are
  rasterized on a thread of the overlay's own; the present draws the last finished picture of the panel shown now
  (a panel shown or changed appears a present or so later). The F10 menu is still drawn on the present (ninjsi,
  larpcity #2505).
- `LARP_REGION_KEEP=1` (off; 1.3): a writable memory region the console instruction layer remembered stays remembered
  until another takes its slot instead of expiring after 4096 answers, so the zeroing loop no longer waits for a
  `VirtualQuery` (milliseconds in the game's large heaps) now and then; on Intel and pre-Zen CPUs. The answer only
  decides how many lines one exception zeroes, never whether a line is written (JiaTonyL33t, larpcity #4396).

## Video memory limit (1.2.4)

`vram_limit` (settings.ini, F10, the launcher's Advanced page; `LARP_CARD_BUDGET_PERCENT=50..90`), off by default:
the budget of the card's memory the layer goes by (`crates/larp-gpu/src/cardmem.rs`) is held to that share of the
card's own memory, so its kept textures and pools stay under it and leave room for OBS, a browser or a second
program. Taken at once. The budget is the lowest of Windows' budget, `--card-budget`, the limit and the memory
watch's trim (below); each is kept apart, so the limit and the watch never overwrite each other, and the log says
which one bounds when that changes (`card memory: the budget is now bounded by ...`). The game's own streaming is
not changed. From cuddlyblanket/larp-frontier (327d704).

## Memory watch (1.2.4)

A failsafe for slow leaks, on by default. A thread wakes once a minute and reads the card's memory against the
system's budget (DXGI), the process's private bytes and working set, the PC's commit, and the layer's own counts by
pool. Nothing is added to the frame: the trim goes through the budget the layer already reads once a frame, and the
notice is an overlay panel behind the flag the present already reads.

- Every 10 minutes a "memory watch:" info line: the card's use and budget, RAM, the slope over the last 30 minutes in
  MB/min and the three categories that grew most. At exit, and in every crash report (`crashes.log`), one summary line.
- A warning when the card's use or the private bytes grow faster than the limit over a whole 30-minute window after
  the first 10 minutes, or when one category grows by more than 1 GB in 30 minutes.
- At or over the trim percentage of the card's budget, the layer holds its budget at the use until it is 5 points under:
  kept mip textures are dropped, empty texture heaps past two go back to the driver, no new heap or card copy is made
  past it. At most one trim per 30 s, logged.
- Still over 95% at the look after a trim, or the commit over 92% of its limit: "Memory running low - save and restart
  soon" at the top of the screen for 15 s, at most once per 10 minutes, logged.

| Switch | What it does |
|---|---|
| `LARP_MEM_WATCH=0` | Turns the memory watch off (lines, warnings, trim, notice). |
| `LARP_MEM_WATCH_WARN_MB_MIN=<MB>` | The warning's slope, MB a minute over 30 minutes (default 20: about 3x what 1.2.3 grows in an hour's bench on a 16 GB card). |
| `LARP_MEM_TRIM_PCT=<0-100>` | The trim's percentage of the card's budget (default 100 since 1.2.4.1, from DelusionFix: a full card is not trimmed; `90` the old point); `0`: never trim. The low-memory notice needs the use over the budget after a trim, or the commit over 92%, at 3 looks a minute apart. |
| `LARP_HEAPS_GIVE_BACK=0` | Card memory near its budget (on by default since 1.3; `0` as before): while the card's use is at 90% of its budget or more (or past the target; the memory watch's trim counts too), larp's 128 MiB card heaps for streamed geometry and ray tracing keep no empty heap (one while one was made in the last 10 s), none is made ahead, and the empty ones are released by the worker `larp-heap-ahead` within 100 ms (by the memory watch's trim at once). Pieces are cut from the fullest heap's shortest free piece that fits, so heaps empty out. Free space inside a heap that still holds a piece is not given back (nothing is moved). A heap a draw needs is still made, counted and warned about at most once a minute (`card memory near its budget: ...`). The 5 s `heap ahead` line ends with `give-back (LARP_HEAPS_GIVE_BACK=1): the card near its budget now yes/no ..., card heaps released empty N (X MB), made on demand near the budget N ...; free in the layer's heaps X MB on the card ...`; the memory watch's lines add `geometry heaps released N (X MB)`. |

## Card memory on small cards (1.4, off by default, being tested)

For cards with 6-12 GB, where 1.3 players went past the card's budget and the card paged to the PC's memory
(#302, #311, #313, #318, #320). Each switch is off by default and has its own A/B; each adds its counts to
a periodic info line. On a 16 GB card the bench meets the small-card rules with `LARP_VRAM_BUDGET_MB=7000` (about an
8 GB card's budget): the trims and give-backs then run as on an 8 GB card, but a 16 GB card does not page past that
budget, so its frame rate past it is not an 8 GB card's.

| Switch | What it does |
|---|---|
| `LARP_VRAM_BUDGET_MB=<MB>` | Test aid: the layer's card budget is treated as this many MB (at least 1536), the same as `larp run --card-budget <MB>` (the lower holds), for runs that set switches as environment variables. The card counts as a card of that size for the small-card rules below. The log's `card memory: budget N MB (--card-budget, LARP_VRAM_BUDGET_MB)` line says it took. |
| `LARP_HEAPS_FREE_RANGES=1` | Free space inside partly used card heaps (geometry, ray tracing). `LARP_HEAPS_GIVE_BACK` gives back only empty heaps, and a piece is never moved, so at 95% of the card's budget or more (and for 5 s after the memory watch's trim) the heaps are emptied faster: idle chunks of the reserved geometry and ray-tracing buffers are unmapped after 250 ms instead of 2 s (their pieces go back to the heaps), pieces are still cut from the fullest heap, and every empty card heap is released by `larp-heap-ahead` within 100 ms (no spare kept) and by the memory watch's trim at once. The 5 s heap line adds `free ranges (LARP_HEAPS_FREE_RANGES=1): at 95% now yes/no (use U of B MB); idle chunks unmapped early N (X MB back to the heaps); card heaps released N (X MB given back); memory watch trims N; free inside partly used card heaps X MB in N heaps (longest free piece X MB)`. |
| `LARP_HEAPS_BUDGET=1` | Budget-aware card heaps. A take short of room in the card heaps (geometry, ray tracing) made a whole 128 MiB heap on demand whatever the card's use (the parlour's 3070 made 3 at 106% of its budget, +403 MB). With `1`, when one more heap would take the use past the target (by the last look's figures, no lock and no call), the take looks at the heaps' free space once more, asks a trim with no wait (idle chunks unmapped early for 2 s; the kept textures make a heap's room at the next frame's trim, up to 512 MB between two trims), and then makes a 32 MiB heap instead of 128 MiB (every piece fits one). A draw never fails for it. The 5 s heap line adds `budget (LARP_HEAPS_BUDGET=1): card takes short of room past the target N (room found at the second look N); trims asked N; small heaps made N (X MB, Y MB not made against 128 MiB heaps); small card heaps held now N`; heaps released are counted in MB by their own size. |
| `LARP_SMALL_CARD_TRIM=1` or `<90-95>` | Earlier trims on small cards: on a card of 12 GB or less (its own memory, or the launch's budget where lower, so `LARP_VRAM_BUDGET_MB=7000` makes a 16 GB card one) the memory watch's trim comes at 93% of the card's budget (`1`) or the percentage given, instead of at the budget itself, and the "Memory running low - save and restart soon" notice shows after 2 looks over the budget after a trim instead of 3. Since 1.2.4.1 the trim waited for the budget, and a trim there holds nothing (the hold is the use, over the system's budget). `LARP_MEM_TRIM_PCT` still wins. The memory watch's start line says `a small card (N MB, LARP_SMALL_CARD_TRIM): trims at P%`; each trim has its line (`memory watch: trim: ...`, with kept textures and geometry heaps given back), and the 10-minute line counts the trims and MB given back. |
| `LARP_KEPT_AGAIN=1` | Kept-texture thrash (#61): on 8 GB cards 868-923 of every 1,000 dropped kept textures were asked for again (29 GB dropped and read again in 14 minutes on #313). With `1`, a kept texture asked for again within 60 s of its drop is protected while it is found or asked again at least every 5 minutes, up to 3 of 4 of the kept textures' count; when a protected one comes up to be dropped (by the cap or the budget, in any `LARP_MIDLAYER_BUDGET` order) it is kept as if new and the next one goes, at most one pass a kept texture each frame, so the budget's drops still happen. Its 30 s line: `kept textures asked again (LARP_KEPT_AGAIN=1): the last 30 s: drops N, asked again N (X per 1000 drops; within 60 s N), drops passed over (protected) N (X MB kept); the run: ...; textures protected now N`. The A/B's measure is `again_per_1000_drops` of the mid-layer line, the same in every mode (aim: well under 300 on a small card); the baseline arm is `LARP_MIDLAYER_BUDGET=age`. |
| `LARP_SPIKE_GIVE_BACK=1` | Memory back after a burst (#318: a 4050 at 116% with the map open stayed slow after it closed). A burst is the card's use past its budget, or up a tenth of the budget within 10 s. Once the use is back under the budget (and down a twentieth of the budget from the burst's peak, or the burst 60 s old) for 10 s in a row, for 60 s: the streamed textures' pools keep 2 empty heaps (not up to 64), the card heaps keep none and none is made ahead, and idle chunks of the reserved buffers are short-held, so what the burst left empty goes back once. Log: `card memory: a burst (...)` and `card memory: back under the budget for 10 s after a burst (peak X MB ...)`; the 5 s heap line adds `spikes (LARP_SPIKE_GIVE_BACK=1): bursts N, given back after them N (texture heap spares X MB, card heaps X MB), giving back now yes/no`. In every run (switch or not) the 5 s heap line now ends with `the card over its budget X s of the last 5 s (Y s in the run)`, the bench's measure for all of these switches. |
| `LARP_RT_REHYDRATE_SLIM=compact\|positions\|1` | Card memory for the ray-tracing structures the title rehydrates (loads prebuilt). `compact`: a rehydrated bottom level without `ALLOW_UPDATE` is built with `ALLOW_COMPACTION`; 30 frames later, once the card has written its compacted size, a frame's first build call copies it in COMPACT mode into a slab range of that size (at most 128 a frame, no CPU wait), and the layer points its record at the new range only after that submission has finished and only if the record is still the build copied; the old range is freed once no top level built over it and no list that used it holds it. A copy must save 1 KiB and 1/8 of the range. `positions`: no bottom level's copy of positions (36 bytes a triangle) is written while no replacement in use binds the pool (`u254`); the shipped reflection replacements do, so this saves nothing unless `LARP_SHADER_REPLACE=0`. `1`: both. The 5 s line `LARP_RT_REHYDRATE_SLIM=... in the last 5 s: rehydrates compacted N (X MB -> Y MB, Z MB saved), not worth it N, ..., abandoned N (...); copies of positions not written N (X MB saved) \| kept (a replacement in use reads them); waiting N, copies in flight N; so far ... saved`, and one at exit. Picture risk: a late or wrong remap shows as missing or garbled RT shadows or reflections on newly loaded props; check the abandoned counts and compare screenshots with a run without the switch. |

## Threads and memory (GIMZZY ports, 1.2.3)

From GIMZZY's larp fork v3.0.0 (GPL-3.0-or-later). The thread set (`LARP_RECORD_SIDE` with its `priority` part,
`LARP_PRIORITY_BOOST=keep`, `LARP_DENORMALS=flush`) is on by default since 1.2.3. `=0` turns each off. The rest is
off unless set.

- `LARP_RECORD_SIDE=report|verify|1` (default `1`, `0` off): the title's render, recording and submit threads sorted from its job pools
  (`report`/`verify` only count and say). `1` with `LARP_RECORD_SIDE_PARTS=priority,reserve` (default `priority` only):
  `priority` holds the render and recording threads at the job pools' priority (highest); `reserve` binds them to
  the top `LARP_RECORD_SIDE_RESERVE` (10-12, default 10) fast processors and the pools to the rest
  (`LARP_RECORD_SIDE_POOLS=wide`: pools 0 and 1 on the slow cores too). `reserve` needs a hybrid CPU (or one with
  cores under different caches) and `LARP_CORES=fast`; on a CPU whose cores are all alike it binds nothing.
  `LARP_RECORD_SIDE_CYCLE=<s>` (testing) cycles the arms; `LARP_RECORD_SIDE_BOOST=cycle` adds a wake-boost arm.
- `LARP_PRIORITY_BOOST=keep|report|0` (default `keep`): the title turns Windows' wake-up priority boost off for the
  whole process at its start; `keep` leaves it on.
- `LARP_DENORMALS=flush|keep` (default `flush`): title threads start with denormal floats flushed to zero (FTZ/DAZ), as the console runs
  them. GIMZZY found the title's audio otherwise decays into denormals and the mixer's CPU time grows over a long
  session until the sound crackles (after 20-30 minutes).
- `LARP_BULK_CORES=1|after_warm|report`: on a hybrid CPU, the pipeline makers, the blob writer and the
  DirectStorage workers run on the E-cores (`after_warm`: once the menu's pipeline warm is over). Nothing on CPUs
  without E-cores.
- `LARP_FIRST_DRAW=verify` (or `1`): a pipeline the game creates in play is made at once and kept, so its first
  draw finds it made instead of being skipped while it is made. The kept pipelines take more process memory
  (about 3.7 GB with a warm cache). For cold caches only.
- `LARP_QUAD_WARM=targets` (off; default `keys`; 1.3, A/B): the start also makes ahead, for its blob, the quad
  mask variant (dithered fade) of every listed graphics pipeline drawing to the same target set (render target and
  depth formats) as one a draw asked a variant of (`quad-pipelines.txt`), used or not; by default only the used
  pipelines' and the asked ones'. Against variants compiled at their first draw in play (8 to 22 a run, up to 2 s
  each). Some 13,000 more variants: a longer first-start menu, more memory and driver cache. The log's
  `pipelines: those of the title's creations in earlier runs are queued` says `quad_rule` and `quad_target_sets`
  (a patch for larp-dilih 1.2.1 shared by the owner, author unknown).
- `LARP_WC_KEEP=1`: the title's write-combined heap keeps a freed allocation's pages committed (up to
  `LARP_WC_KEEP_MB`, 64) so the next allocation there needs no `VirtualAlloc`.
- `LARP_HEAPL_KEEP=1`: the title's small-block heap ("heap L") keeps its empty 64 KiB pages mapped instead of
  unmapping them every frame (about 1,800 maps and unmaps a second); the title's release runs only at
  `LARP_HEAPL_KEEP_REGIONS` (256) listed regions or `LARP_HEAPL_KEEP_MB` (64) of empty pages.
- `LARP_MEMORY_SAVER=on|auto`: idle copies in the PC's memory are let go after 5 s instead of 10 (`auto`: with
  32 GB of RAM or less).
- `LARP_AUDIO_DEVICE_MS=<ms>` (at most 200): a shared-mode WASAPI stream the game asks with a shorter buffer is
  asked this long (fewer crackles when a frame runs late; adds up to that much latency). In a test run the hook went
  in but the game's stream was never seen asking a shorter shared-mode buffer, so nothing changed.
- `LARP_NVPROFILE=report|0`: the NVIDIA driver profile step at start only reads and says what it would write
  (`report`), or is skipped (`0`). Unset or `1`: as before.

## DelusionFix 1.6.0 ports (1.2.4)

From DelusionFix v1.6.0 by DelusionalWizard (GPL-3.0), which carries them from CNF's larp source of 2026-12-07.
All off by default; each is read once.

| Switch | What it does |
|---|---|
| `LARP_BYPASS_GAME_TAA=1` | The title's TAA setting, left at "default", is written as off while DLSS or FSR answers in place of the title's own upscaler. A TAA value chosen in `settings.ini`, F10 or the launcher stays. Check the picture (edges, shimmer) with it. |
| `LARP_EVEN_PACING=1` | The title's blocking wait for a frame to begin ends one frame interval (the title's own, e.g. 33.3 ms at a 30 fps cap) after the last frame began, instead of at once after a late frame (which caught up in a burst of short frames). A sleep that overshoots by under 2 ms keeps the cadence; a missed start begins a new one. Only matters where the frame rate reaches the title's cap. From Zelbrad's fork (CREDITS.md), via larp-frontier. |
| `LARP_KEPT_MAX_MB=<MB>\|auto` | A cap on the bytes of the streamed mip textures the layer keeps after the title let them go (found again, they are not decoded again), checked once a frame with the trim to the card's budget; the oldest go first. `auto`: a 24th of the card's memory target, within 128 MB-1 GB (DelusionFix's 24th; 512 MB up to a 12 GB target). Unset: the same 24th on every card since 1.2.4.1 (before, only on cards of 12 GB or less; settings.ini `kept_auto_cap = off` or `LARP_KEPT_AUTO_CAP=0` turns it off; since 1.3 RC4 `LARP_MIDLAYER_CAP`, on by default, lets it grow into the card's spare room). With no card budget reported only a number keeps anything (larpcity/larp #2544). settings.ini `kept_textures` (2 to 16 GB) sets a cap too. `LARP_KEPT_MIPS_MB` (CNF's name) is read when it is unset. |

## larpcity/larp v1.2.6-rc.1 ports (1.3)

From larpcity/larp v1.2.6-rc.1 (GPL-3.0-or-later). The three switches are off by default, to be A/B tested; each is
read once at start.

| Switch | What it does |
|---|---|
| `LARP_RESIDENCY_PRIORITY=0` | On by default since 1.3 (`=0` turns it off); since 1.3.2 off by default on cards of 12 GB or less, where the priorities cost video memory (`=1` turns them on there). Windows video-memory residency priorities: render targets, depth twins, frame generation and sharpening surfaces and the card's buffer heaps high; textures and buffers shaders write, and buffers in card memory the CPU maps, above normal; upload, read-back and shared buffers low; streamed and sampled textures stay normal. Under memory pressure (6-12 GB cards) Windows then pages out cold streamed textures before the frame's own targets. |
| `LARP_DESCRIPTOR_STRIPES=1\|2` | The locks behind writes to host descriptor slots: `0` (default) 64 locks by the slot's low bits; `1` the slot hashed onto up to 1,024 locks, `2` up to 16,384, scaled with the heap's size. May help when different slots share a lock; one slot still takes one lock. |
| `LARP_TEXTURE_AT_CACHE=1` | Each recording thread remembers which resource a texture placed in the game's memory is (by address and description), so a repeat takes no shared lock. At most 16,384 entries a thread. |

Always on: when the game's spatial audio setup fails on the default playback device (a virtual audio router such as
SteelSeries Sonar, or a device that refuses spatial audio), the log names the failing call, and the setup is tried
again in stereo, then on the other working playback devices (headphones first, then speakers, then the rest),
instead of the game running silent.

## larpcity/larp v1.3.0 ports (1.3)

From larpcity/larp v1.3.0 and its main branch to 2fb7dd361 (GPL-3.0-or-later). The three switches are off by
default, to be A/B tested; each is read once at start.

| Switch | What it does |
|---|---|
| `LARP_DSTORAGE_READERS=1` | Every DirectStorage worker reads an archive through a handle of its own (reopened from the file's, kept for the next read), instead of all of them queuing on the file's one handle, which Windows serves one read at a time. Only on a drive that reports no seek penalty (an SSD); a hard disk, or a drive that does not answer, reads as before. |
| `LARP_UNSPILL_FALLBACK=1` | Shader translation: when a program's scalar pairs parked in lanes that also hold other scalars cannot all get registers, they are moved one scalar at a time instead of the whole program being left with its lane spills. Only programs short of registers change; every shader is translated again once when it changes. |
| `LARP_RT_INDEX_ALL_BLOCKS=1` | Ray tracing: the size of a mesh's packed index buffer is taken from all of its block records, not the first 4,096, so a very large mesh's indices are copied whole (before, the copy could end short and the build read past it). Those meshes' structures are built again once. |

Always on (crash and race fixes that change no picture): a queue's held wait or signal keeps its own reference to the
fence, so a fence the game releases meanwhile is not used after it is freed; a descriptor table whose list before is
short of a record, word or place is built whole (the "index out of bounds" crash after about 30 minutes); a
rectangle draw's vertex range is checked in 64 bits; a sampler's record left in a slot of a heap of views gets a null
view instead of a sampler made there; and barrier sync scopes the D3D12 rules do not allow (NONE with an access, ALL
with other bits) are widened to ALL.

## larpcity/larp open pull request ports (1.3)

From larpcity/larp's open pull requests #3092, #2910 and #3895 (GPL-3.0-or-later). The two switches are off by
default, to be A/B tested; each is read once at start.

| Switch | What it does |
|---|---|
| `LARP_TEX_EARLY=1` | A mip handle's texture is made ahead of the submission that drains its upload, on one thread of its own (`larp-mips-textures`), once its read was detiled (or a loaded texture's bytes were), instead of on the submit thread in the middle of recording a list (`Host::mips_send`). At most 256 textures and 64 MB made early wait for their drain; past that, the drain makes the texture as before. One the card has no memory for when made early is made again by the drain. Takes the place of `LARP_TEX_AHEAD=1` (which makes them on the 16 storage threads, all waiting on the allocator's lock) when both are set. Diagnostics builds log `mip handles' textures made early per frame` every 5 s. |
| `LARP_ANISO_16=1` | Every anisotropic sampler filters at 16x: the game's own samplers and the shaders' static ones (the title asks 2x to 8x). Sharper roads, wood and shores at a slant under DLSS/FSR's lower render resolution. Point and bilinear samplers are left as they are. On NVIDIA the 16x forms of the title's static samplers are made after the title's (places 25 to 28), so pipelines that use one get blobs of their own, compiled once on the first run with it on; off, the samplers, places and blob names are the same as before. |

Always on: when the streaming budget is lowered (`--stream-budget`, `LARP_STREAM_AUTO=1`), the title's small stream
category budgets (16 MB or less) keep their own size, capped at the new pool budget, and only the larger ones are
lowered by the pool's ratio (#3895: lowering them all left the map on its loading screen at 2000 MB). Nothing
changes when the budget is not lowered.

## larp-frontier v2026.12.08-exp2 ports (1.3)

From cuddlyblanket/larp-frontier's EXP1 and EXP2 builds (GPL-3.0-or-later; CREDITS.md names where each came
from). Each switch is read once at start.

| Switch | Default | What it does |
|---|---|---|
| `LARP_HAIR_SHADOWS=stripped\|guarded\|pairs` | `stripped` | The hair's two tiled self-shadow programs (`b4b0427232707598` CS_ShadowRenderTiledMiscHairPPPC, `abd7a22106898c66` CS_ShadowRenderTiledMiscHairAlphaPPPC), for over-bright hair with the sun behind a character: `guarded` keeps the stall guard's cautious half in their stripped form, `pairs` runs them whole with two console lanes to a host thread instead. Only those two programs translate again when it changes. Since 1.3-rc4 both are lane pairs by `LARP_TILED_SHADOWS` (on by default), so this switch only matters with `LARP_TILED_SHADOWS=0`. |
| `LARP_RCP_ROUNDED=0` | on | Turns off the reciprocal fix: a `v_rcp_f32` that a rounding to a whole number reads soon after is moved to the rounded reciprocal, where the host's divide can be one ULP high (NVIDIA) and `ceil(w * rcp(w / 2))` came out a whole step high. That put screen-space reflection rays in the wrong tiles: 4 x 4 squares on water, boats and glass. |
| `LARP_LEGACY_MUL=fast` | off | Every legacy multiply (0 times anything is 0) as a plain product whose NaN result is 0: one compare instead of two and an or. Differs only for a NaN times a non-zero number and the sign of a zero product; check the picture. Taken before `LARP_LEGACY_NEUTRAL` / `LARP_LEGACY_FINITE`. Translates the shaders again. |
| `LARP_SOFTWARE_RT=1` | off | The ray-traced programs keep the game's own structure walks, run in software, instead of host ray queries. On cards without ray tracing tier 1.1 (GTX 10/16, RX 5000, Vega), which refuse those programs otherwise (the effects are left out, as in 1.2.4.2), the effects run; slow and untested there. On any other card, to compare. Only the ray-tracing programs translate again. |
| `LARP_TILES_AFTER_COPIES=0` | on | Turns off the wait that puts the graphics queue behind the copy queue's writes before mapping or unmapping chunks of the streamed geometry buffers (a race the D3D12 debug layer flags; a page fault on an RX 9070 XT). |
| `LARP_OWNED_SLABS=1` | off | The card's copies of memory the GPU owns (up to 1 MB each) are placed in shared 16 MB heaps instead of each being a committed buffer (a kernel call on the render thread each; about 210 at a frame reset, 2,300 at the world's entry). The heaps kept stay within twice the bytes of copies alive plus 64 MB; past that a copy is committed as before. After `LARP_COPY_SLABS`' standing pieces. |
| `LARP_COMPILER_GUARD=0\|1` | on for AMD and Intel cards, off for NVIDIA | `=1` or `=0` forces it on any card. Each host pipeline creation runs inside a Windows exception guard: a crash in the driver's shader compiler (Intel's `igc-default64.dll`, AMD's `amdxc64`) leaves that pipeline out and the game goes on, with `host pipeline: the driver's shader compiler faulted, caught` and the module and offset in the log. Not caught: a compiler that ends the process itself, or a fault the driver answers with a removed device. |
| `LARP_LOG_PIPELINE_COMPILE=1\|<file>` | off | A line written and flushed before every host pipeline creation (thread, load or make, kind, blob, shaders), on stderr or appended to the file; with the guard, a `pipeline-compile-CRASH` line for each fault caught. |
| `LARP_DSTORAGE_FILE_READS=1..64` | no limit | The most DirectStorage archive reads at once; `2` for the game on a hard disk or a slow SSD. |

Always on: a shader-cache file another process published while this one converted the same shader (the
precompile and the game, or two runs) is a hit, not an error; `LARP_STACKS` times that are too large or not
numbers no longer stop its thread; the log names any other replacement shader folder that exists but lost to
the one taken.

## Picture fixes from other larp forks (1.3)

From larpcity/larp's pull requests and other larp forks (GPL-3.0-or-later; CREDITS.md names where each came
from). Each switch is read once at start. Fixes are on; `=0` turns one off to compare.

| Switch | Default | What it does |
|---|---|---|
| `LARP_FOG_TILE_BOUNDS=0` | on | Turns off the bounds check in the fog reconstruction's tile classifier (`022eb4531da1421b` CS_GenerateRayCoords): its last group of each row and column reached one tile past the visible grid and took work-list slots from visible tiles, which then kept last frame's sky colour (rectangles of sky on poles, trees and people while panning past a bright sky). Only that program is translated again when it changes. |
| `LARP_WATER_LDS_GUARD=1` | off (1.3 playtest) | Turns off the guard on two more programs' reads of group memory by lanes the console keeps idle (as for the programs already guarded): the water's patch culling (`cbf9b65f2249ba96` CS_CullWaterPatchesUsingCalmingInfo; an NVIDIA Xid 109 report) and the plane shot (`bad01f53f53248e5`; an out-of-range read caught by Nsight Aftermath). |
| `LARP_TURN_LIMIT=1` | off (limit taken out) | Leaves the game's limit on the camera's turn between two frames in place. Without it the limit is taken out (one jump in the game's code at title+0x8752d4 made `nop`s, build 1.0.2.1): above about 330 degrees a second the game turned the last frame's camera only part of the way towards the current one, and the motion vectors made from it were far too short (105 pixels where the picture moved 530), so DLSS, Ray Reconstruction and frame generation doubled and broke up the player, the car and the background in fast turns. The log says `hook: motion vectors follow the camera through fast turns`. |
| `LARP_EXEC_LOAD_SKIPS=0\|1` | auto | The console decides once per wave whether to run a stretch of scalar constant loads (`s_cbranch_execz`); the translation made that a per-lane branch, and in the terrain programs that feed the shore (`MSTS_VS_TerrainTransformPassthrough_*`) sand and seabed "sheets" stood up through the water near the shore. With the fix those skips are a vote of the whole wave. `auto` (unset): that terrain family on cards with 32-lane waves (NVIDIA); `1`: every eligible wave64 compute program on any card; `0`: off. |
| `LARP_LOCAL_SHADOW_CLASSIFIER=0` | on | Turns off the whole-wave rule for the ray-traced local shadows' tile classifier (`2620618869072a85` CS_RTConstantCostShadowsTileClassificationNormalCones). Without it each 32-lane half of a console wave decided for its own 8 x 4 tiles whether a lamp's shadow is traced or taken flat: flat 16 x 16-pixel blocks in horizontal bands in lamp and car-light shadows. Only that program is translated again when it changes. |
| `LARP_THICK_SLABS=1` | off | Straight seams or stripes through the clouds, to test: a thick 3D texture deeper than one tile block (the clouds' volumes) laid out as the console's address library does, each depth slab of 16 slices holding the whole mip chain, every mip at the full block depth, and a mip's depth no longer keeping it out of the mip tail. Off, each mip's slabs are packed together, so the second slab of a volume (64 x 64 x 32 RGBA8: 0x80000 on the console) was read from other bytes (0x60000). Changes texture sizes, not shaders (`crates/larp-formats/src/texture.rs` `thick_slabs`). larpcity/larp issue #3845 (garlique). |
| `LARP_RESOLVE_VOLUMETRICS_WHOLE=1` | off | Ours. Runs the volumetrics resolve (`89ed0b981f99573c` CS_ResolveVolumetrics, fog and sky haze to the screen) as one console wave of 64 lanes on cards with 32-lane waves (NVIDIA), as the whole-wave rule; off, each 8 x 4 half of its 8 x 8 tile ORs its own fog-volume masks, the only sky or atmosphere program still translated approximately (`shader: wave64 program in an approximate 32-lane form` in the log names each such program when shaders are prepared). Only that shader is prepared again. |
| `LARP_INTERP_HIGH_HALF=0` | on | (Moved on by default; its row above.) The 16-bit pixel interpolation lowered as the instruction says: output modifier, clamp, and the destination half op_sel names. Off, smoke, fire, blood and car-window effects could draw as solid blocks or rectangles. |
| `LARP_TILED_SHADOWS=0` | on (lane pairs, 1.3) | Hair and see-through shadows without blocky or lit edges on NVIDIA: eleven tiled shadow programs (`CS_ShadowRenderTiledMisc*`, `CS_ShadowRenderTiledCascadesAlpha*`, the hair's among them) run as lane pairs, two console lanes to a host thread, as larpcity's main (PR #2586, aptenstudio) and other forks run them. The list is #2586's ten and MiscCB (`crates/larp-shader/src/emit/by_hash/tiled_pairs.rs`). `=0` (or `off`) gives them larp-dilih's earlier stripped form, which ended tile blocks here on 2026-12-05 but with lamp shadows Medium lit the edges of hair (owner, 2026-12-09); while it is on, `LARP_HAIR_SHADOWS` changes nothing. Only those programs are translated again when it changes. |
| `LARP_TILED_GUARD=whole` | off (cautious half left out) | larpcity PR #432's final form (brunofgmag), to A/B against blocky, flickering or over-bright shadows: the nine tiled shadow programs of `LOOPS_OPEN` (`CS_ShadowRenderTiledCascades*`, `CS_ShadowRenderTiledMiscAlphaPPPC` and the hair's two PPPC programs) keep the whole stall guard in their stripped form, its cautious half included (skips in front of a region that reads lanes and has a loop), and a program whose parked scalar pairs do not all get registers moves them one scalar at a time (as `LARP_UNSPILL_FALLBACK=1`). Off is larp-dilih's form, #432's early one, which leaves that half out; on larpcity's main that form hung an RTX 4080 (Xid 109), and `whole` is the safer of the two, so it is not held back by `LARP_DEV`. With the default lane pairs (`LARP_TILED_SHADOWS` unset), the three programs on both lists take lane pairs and the other six the whole guard, as larpcity's main has them. Every shader is translated again once when it changes (the unspill half reaches every program). |
| `LARP_FMA_SPLIT=0` | on (1.4) | On by default in 1.4; `=0` gives the old `FMad` form. The console's fused f32 multiply-adds (`v_fma_f32`, `v_fmaak_f32`, `v_fmamk_f32`, `v_fmac_f32`) translated as a multiply then an add (no fast-math flags, so the driver keeps them apart) instead of DXIL `FMad`, which a driver may or may not fuse. On NVIDIA the tiled cascade shadow program without the constant buffer (`ab5455fc6abb804f` CS_ShadowRenderTiledCascadesAlpha) rebuilt a geometric normal from a difference of near-equal fused products that came out wrong under `FMad`: sunlit faces and skin shadowed themselves in hard 16 x 16 squares and an X-shaped cross. Its twin with the constant buffer (`922e1d0ee1e19a85`) uses unfused `v_mad_f32` and was fine. In the bandaid larp fork the tile-border jump went from +59.7 to -2.3 (of 255). `v_mad_*`/`v_mac_*` (a multiply and an add already), f16, f64 and mixed-precision multiply-adds and `v_div_fmas_f32` are left as they were. `LARP_RR_RT_BLEND`'s history cap looks for the blend's `FMad`; if that blend is a fused multiply-add it finds nothing with the split on (not checked). Part of the shader cache key: toggling it recompiles all shaders (15 to 20 min there). From the bandaid larp fork (CREDITS.md). |
| `LARP_RT_TMIN_CLAMP=0` | on | Turns off the clamp of a ray query's start distance (t min) to +0.0 in translated ray-traced shaders. A negative t min given to the card's trace is undefined, and one with t min <= t max < 0 traced a ray behind its origin; every ray query whose t min is not a constant of 0 or more is clamped, and a ray with t min <= t max < 0 (or a t min that is not a number) counts as invalid. |
| `LARP_NO_LIVE_QUADS=0\|1` | on for AMD cards under Windows, off elsewhere | Pixel shaders whose cut-out (killed) pixels would carry on with their 2x2 quad (`structure::live_quad_sources`: an `s_wqm` of the live mask after a kill) are translated in the other form, where those pixels leave at the kill. On AMD's Windows driver the first form removed the device (0x887A0006, a page fault inside no allocation) when some weapons were drawn (#286; larpcity/larp #353, #430). `1` takes that form on any card, `0` never (only as the fallback when the first form does not translate, as before); a comma list of 16-digit shader hashes takes only those. Unset on NVIDIA and Intel, and under Wine, nothing changes. Edges of alpha-tested surfaces can differ slightly. The log says which form at start (`shader translation: killed pixels ...`). In the shader cache key (the effective value): the first run after it changes prepares every shader again. |
| `LARP_HEAP_FIRST_LANE=0\|1` | on for AMD cards under Windows, off elsewhere | In pixel shaders, a descriptor heap index that is not a constant and not marked non-uniform (`NonUniformResourceIndex`) is read from the first lane (`waveReadLaneFirst`) before the heap clamp. Such an index comes from a table the shader reads with `rawBufferLoad`, so it sits in a per-lane register although it is the same in every lane; AMD's Windows compiler (`amdxc64.dll`, RDNA 2/3/4) could turn it into a view-heap address out of bounds in pixel shaders with live-quad or divergent control flow and remove the device (0x887A0006; an RX 9070 XT after about five minutes in the world, #345). Other stages are left as they are (their lanes keep their own indices), and so are programs translated in lane pairs. `0` turns it off, `1` turns it on for any card; unset on NVIDIA and Intel, and under Wine, nothing changes. In the shader cache key (the effective value): the first run after it changes prepares every shader again. From larpcity/larp e63f5f1 (#151, #636; weidana678, after iceboerg00/larp-amd 5d7f95f), ported by simo292a in #345. Not yet run on an AMD card here. |
| `LARP_LOD_HOLD=1` | off | Since 1.4 off by default, as in 1.2.4: the game keeps its own world LOD scale (its LOD start-up writes 1.0 and a later init 0.0 about 40 s in, so a settings file's "Object detail distance" (`lod_scale`) is not kept). `1` holds the world LOD scale at `lod_scale` (checked every frame in the world; the log says `object detail distance put back to ...`, 16 lines at most). |

To A/B the tiled shadow switches: `LARP_DEV=1`, lamp shadows Medium (the most the settings guard allows), and two spots, each looked at for a minute with the camera still and then panned: a character with the sun behind them (backlit hair) and a street lamp at night with an NPC casting its shadow under it. Four runs, one switch set each: `LARP_TILED_SHADOWS=0` (the earlier form, no fix), the default (lane pairs), `LARP_TILED_SHADOWS=0 LARP_TILED_GUARD=whole`, and `LARP_TILED_GUARD=whole` (lane pairs and the whole guard, larpcity's main). Look for 16 x 16 blocks or stair steps on shadow edges, lit hair edges, flicker and missing shadows; and compare frame and GPU ms. Each arm translates its shaders on its first run (`LARP_TILED_GUARD` all of them), so judge speed from a second run of the arm.

## dsvk/bandaid ports (1.3)

From dsvk/bandaid (GPL-3.0-or-later; CREDITS.md names where each came from). Performance changes, all off
by default for A/B runs; each switch is read once at start.

| Switch | Default | What it does |
|---|---|---|
| `LARP_MESH_WARM=0` | on (1.3) | A mesh pipeline made in play is drawn with once on the pipeline worker that made it, into a list of the worker's own that is closed and never run, so the driver's compile of it (done at a mesh pipeline's first draw, not at its creation) lands on the worker and not in a frame. Log: `a mesh pipeline made in play drawn with once on its worker`. |
| `LARP_TEX_AHEAD=0` | on (1.3.3) | A mip handle's texture is made where its read lands and is detiled (on the DirectStorage worker that served the read), before its upload is queued, instead of at the first submission that drains the upload (`Host::mips_send`, under the submission's lock). The same texture, made once, by whoever comes first. |
| `LARP_D3D12_BACKGROUND` | background work off since 1.3 RC4 (`=1` leaves it as it is) | The D3D12 runtime's background processing (the driver compiling shaders again on its "D3D Background Thread"s, for minutes after pipelines were made or loaded) is switched off for the run (`ID3D12Device6::SetBackgroundProcessingMode`). The shaders the driver would have improved stay as first compiled. Log: `the runtime's background shader work is switched off`. **Needs Windows Developer Mode** (`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock` `AllowDevelopmentWithoutDevLicense=1`): without it the runtime refuses the call and the threads keep running; the log then has a warning, `the runtime's background shader work could NOT be switched off ... ok=false windows_developer_mode=off`, `LARP_D3D_BG_IDLE` lowers the threads, and the launcher's Game page shows **Windows Developer Mode is off** with **Turn on (needs administrator)**, which runs `larp windows-dev-mode` as administrator (it sets that value; Windows Settings > System > For developers turns it off again). Found by cRxw21: without Developer Mode 8 "D3D Background" threads stay busy in `nvgpucomp64.dll`; with it, `ok=true`. |
| `LARP_D3D_BG_IDLE=0\|1\|driver` | on only when the runtime refused (or the device has no `ID3D12Device6`); off when the background work is switched off or `LARP_D3D12_BACKGROUND=1` | The driver's background compile threads go to idle priority (`THREAD_PRIORITY_IDLE`; their affinity is kept), so they use only processors nothing else wants. Found by their thread description (`GetThreadDescription`: a name holding both "d3d" and "background", never one of larp's own), once the device is made and again at 2, 5, 10, 20, 30, 45, 60, 90 s and 2, 3, 4, 5, 7 and 10 minutes. `=1`: on whatever the runtime said; `=0`: off; `=driver`: also unnamed threads whose start address (`NtQueryInformationThread`, `ThreadQuerySetWin32StartAddress`) lies in `nvgpucomp64.dll` (off by default: such a thread may also compile for the game's own pipeline creation). Log: `LARP_D3D_BG_IDLE: the driver's background compile threads at idle priority` with `found`, `lowered`, `already_idle`, `failed`, `unnamed_compiler_threads_left` (what `=driver` would add) and `threads` (each name with the module it began in). |
| `LARP_QOS=high` | off | The process opts out of Windows' throttling of its execution speed (`PROCESS_POWER_THROTTLING_EXECUTION_SPEED`), which tags it High quality of service whatever its window's state; without it Windows rates a covered or only visible window Medium or Low and may put its threads on efficiency cores. Matters on hybrid CPUs (Intel 12th gen and later). |
| `LARP_ARENA_KEEP=<MB>` | off | Up to that many MB of the streamed-memory arena's pages given back stay committed, in place of a decommit (`VirtualFree`) at each block given back and a commit of fresh, zero-filled pages at the next hand-out there. The title then finds the last owner's bytes in a new block (as on the console, whose pool pages are not cleared either). Kept pages count as committed (they add to the game's commit charge); bandaid runs 256. |
| `LARP_VIEW_PASS_AHEAD=0` | on (1.3) | The once-a-frame pass over the view heap's buffer views (for shaders that pick buffers by index) is made ahead of the frame on the thread `larp-view-pass`, begun at the title's present, into a host list of its own that the first submission holding a list which asked for it sends first. If the pass is not done then, that submission waits for it. The pass then sees the slots the title wrote up to the present (most were seen a frame late already); watch for stale or flickering buffers (characters, foliage, particles) in a play test. Log: `view pass ahead (LARP_VIEW_PASS_AHEAD), a frame: ...` with the frame line, only with `LARP_VIEW_PASS_AHEAD=1` (off by default). (bandaid calls it `LARP_HEAP_AHEAD`; that name is larp-dilih's heap maker here.) |
| `LARP_TRIM=0` | on (1.3) | The two clock reads of every announcement's section of the fed heap's lock (about 8,500 a frame on the title's threads) are left out; they only feed the frame line's "ms the lock was held", which then reads 0. Pairs with `LARP_HEAPFEED_UNLOCKED=1` (bandaid's `LARP_FEED_COPY=unlocked` is the same change). |

## LarpCeption ports (1.3)

From larpalpatin/LarpCeption (GPL-3.0; CREDITS.md names where each came from). Performance changes, all off by
default for A/B runs; each switch is read once at start. The game patches are for build 1.0.2.1 only and compare the
game's bytes at every place first: on a mismatch nothing is placed and the log says so.

| Switch | Default | What it does |
|---|---|---|
| `LARP_SUBRENDER_LPT=1\|<n>\|all` | **on (1) since 1.4**; `0` turns it off | With the recording threads above five (`LARP_SUBRENDER_WORKERS`, or the automatic count): the workers' wakes at a batch of render phases wait until the batch is queued; then, under the queue's lock and before any worker has taken one, the `n` heaviest phases that wait on nothing (by their measured processor time, lighting first) move to the front (`1`: four; `all`: every phase by weight). The card's order of the phases is not changed. Two guards from GIMZZY's `LARP_RECORD_ORDER` (1.4) keep it from stalling: a task is taken first only while it is fewer than 60 numbers above the lowest still queued (a recording thread hands its list on through 64 places, and a task 64 or more ahead of one not yet done holds its thread), and at each row's start, after the game deals out the command chunks, the chunk reserve is raised to 1<<20 (a task taken ahead of its turn takes from it; empty, it would wait for the render thread). Below `LARP_SUBRENDER_LPT_MIN_DRAWS` draws a frame batches are left as queued. Log: `subrender LPT: the heaviest independent render phases first ..., within 60 task numbers ...`, and every minute `subrender LPT: batches left as queued so far` (`light`, `odd`). |
| `LARP_SUBRENDER_LPT_MIN_DRAWS=<n>` | 6000 | With `LARP_SUBRENDER_LPT`: below `n` draws a frame (the last second's mean; 0 until the first second is measured) a batch keeps its queued order. `0`: reorder at any draw count. |
| `LARP_LIGHTING_BOOST=1` | off | With the recording threads above five: the worker running the lighting phase (the longest) runs it at time-critical priority, then goes back to its own. |
| `LARP_LPT_DYNAMIC_POP` | **on since 1.4.1**; `0` turns it off | With `LARP_SUBRENDER_LPT` on (it does nothing with the scheduler off): render phases that wait on a dependency can move too. At a batch's start, those whose dependency is already met count with the others; at each worker's pop, the heaviest phase that is ready by then (3 ms or more and heavier than the queue's head, or any ready one when the head still waits on its dependency) is taken first, and the rest keep their order. Weights are each phase's measured processor time (a moving average by phase and function; the fixed table until measured). Guards: only ready phases move, only within 60 task numbers of the lowest still queued, never past the batch's end, and at most the recording threads less two run out of turn at once, so two always take the queue in the game's order. Not on light frames (`LARP_SUBRENDER_LPT_MIN_DRAWS`). Log: `subrender LPT: dynamic pop (LARP_LPT_DYNAMIC_POP=1) ...`, and every minute `subrender LPT: dynamic pops so far` (`heavier_first`, `past_unready`, `out_of_turn_now`). |
| `LARP_SUBRENDER_GANTT=<file>` | off | With the recording threads above five: writes every render phase a recording thread runs to the CSV `<file>` (`T` lines: frame, thread, task number, phase id, function, start and end in microseconds, moved: 1 at the batch's start, 2 at a pop), and a line a frame (`F`: tasks, threads, first start, last end, span, busiest and idlest thread's busy time, the spread of the threads' last ends, tasks moved). For looking at how the threads share the work; the file grows by about 5 KB a frame. |
| `LARP_JOIN_WAKE=1\|all\|report` | off; **`1` and `all` refused** (1.4) | **Disabled: a known crash during world load.** cRxw21: `=1` crashed 2 runs of 2 within about 1.5 minutes (access violation at larp.exe+0x17aaab reading 0xffffffffffffffff), and LarpCeption's review saw it crash too. `1` and `all` now run as off with the warning `LARP_JOIN_WAKE is disabled: known crash during world load ...`; `report` (no wakes) is still allowed; `LARP_DEV=1` lets a developer try them. What it did: When the game's main thread waits for a task graph that is not done, the job workers of pools 0 and 1 are woken (the game's own wake call) for the work queued in them, instead of that work waiting until Windows runs a worker signalled earlier. `1`: as many as there is work queued (and pool 0's overflow pool); `all`: every worker of both pools; `report`: no wakes. A `join wake:` line every 60 s counts joins, joins with work queued, workers woken and joins over `LARP_JOIN_WAKE_MS` (12). |
| `LARP_WRITEBACK_SKIP=1` | off | The game's `xmem_cache_writeback_range` (a `clwb` loop over up to several MB a frame, for the console's card) is not run after its range is announced to the fed heap, and 0 is returned; the host card reads the fed heap's copies, and the loop only pushed hot lines out of the processor's caches. |
| `LARP_HEAPFEED_WAIT=block` | off | With `LARP_HEAPFEED_UNLOCKED=1`: a send waiting for an epoch's copies to take their bytes spins 64 times, then sleeps until the last copy taken wakes it, instead of spinning 2,000 times and then yielding in a loop (on Windows a yield gives the processor only to threads of the same or higher priority, which can keep a lower-priority game thread holding the bytes waiting). |
| `LARP_VIEW_PASS_CATCHUP=0` | on (1.3 RC4) | With `LARP_VIEW_PASS_AHEAD`: buffer views the title writes after the pass ahead took its look (a ped's new bone or vertex buffer, a weapon switch) are made, and their memory brought up to date, before the lists that read them by index: in each such list as it is recorded, and in the pass's own list at the submission that sends it. Without it they were read with their old view (or none) for one frame (one-frame T-poses in the 1.3 playtests). A pass still being made at a present is made again for the new frame. Log every 5 s: `view pass ahead: slots written after the pass's look, caught up N ...` (with `=0`: `read stale`). |
| `LARP_VIEW_PASS_PRIORITY=above` | off | With `LARP_VIEW_PASS_AHEAD=1`: the `larp-view-pass` thread runs above normal priority, so the pass is done before the first submission that waits for it. |
| `LARP_CORES=spread` | off (`fast`) | As `LARP_CORES=title` (the game's masks translated), but console processor k is the k-th host processor in an order that takes one hardware thread of every core (fastest class first) before any core's second: on one CCD with SMT the game's threads go to different cores first. |
| `LARP_BCPACK_BC7=fast` | off | Streamed BC7 textures are unpacked with BMI2 (on processors that have it): endpoints rebuilt a row at a time, indices summed four bits a pixel in two words, the block packed with PEXT from control-word layouts made once. The same bytes as the scalar path (a test on every control word and on noise). The "unpack" ms on the "dstorage time per request" line times this step. Log: `dstorage: BCPack BC7 blocks made with BMI2`. |
| `LARP_FAST_HEAP_PASS=1` | off | The once-a-frame pass over the heap's buffer views keeps, beside its maps, an index of the watched ranges by start (the views a change of host copies names found by a range search, not a look at each of some 60,000), its list of copies' spans as views come and go (not made anew each pass), and asks a list's refreshes under one lock of its work instead of one each (some 6,000 a pass). The same refreshes and holds. |
| `LARP_HEAP_HELD_SNAP=1` | off | With `LARP_FAST_HEAP_PASS=1` (not in diagnostics builds): the copies the pass only holds (the layer's own card buffers) go to a list as one shared set of 64 buckets, made again only where a copy came or went, instead of one entry each; the submission's overlap check reads the set. Such copies are then held even by a second pass in a frame. |
| `LARP_TEXHEAP_FAST=1\|cache\|late` | off | Streamed textures' placement: `cache`, the card's sizes of a texture description (and whether it goes on 4 KiB) kept per thread for the last 128 descriptions, instead of one or two `GetResourceAllocationInfo` calls a texture; `late`, the card's budget asked only when the heaps there are have no room for the texture, instead of before each. `1`: both. The textures land where they did. |

Fixes from LarpCeption to try, off by default unless the row says otherwise (each read once at start):

| Switch | Default | What it does |
|---|---|---|
| `LARP_SRV_EXACT_OFFSET=1` | off | A typed buffer view that does not begin on an element of its host copy, where no copy of the same bytes on the element's grid exists, is made by byte offset at its exact first byte (on cards with byte-offset views, `ID3D12Device15`), instead of being left empty. |
| `LARP_PLACE_ATOMIC=1` | off | The check that copies placed in the card's memory stay under four fifths of its budget, and the count of what it allowed, are one atomic step: copies made at once on several threads could each pass on the same count. |
| `LARP_SHADER_FLAGS_EXACT=1` | off | After the shader clean-up, the rasterizer-ordered-views flag is cleared when no ordered view is left and the wave operations flag is set when the code has one, so the flags match the code (the validator's rule). Translates the shaders again. |
| `LARP_RT_NULL_GUARD=1` | off | The reads of the game's ray-tracing and BVH structures refuse any address under 64 KiB (a null pointer plus a field's offset) without asking the kernel, as they refuse 0. |
| `LARP_HEAP_INDEX_GUARD=1` | off | The shader clean-up's merges (`LARP_SHADER_OPT` passes 4, 16 and 64) keep two view-heap indices apart when one makes a uniform handle and the other a non-uniform one (a buffer's size query and its loads, which the translation gives handles of their own). Merged into one index, AMD's shader compiler faults while making the pipeline (`amdxc64.dll+0x861b9f`, read 0x8; LarpCity #1723) and the pipeline is left out. Programs without such a pair translate as without it. Part of the shader cache key: its first run translates every shader again. Without the switch, one program is held to the clean-up without those three merges (`c1eee35dbc50a9ef`, CS_UpdateSkinnedAttachMeshTreeParticles, seen faulting on an RX 9070 XT); `LARP_SHADER_OPT=43` does the same for every program. From LarpCeption (`heap_index_kinds`). |
| `LARP_AMD_COPY_BARRIER_GUARD=1` | off | On an AMD card: copy-queue copies that overlap earlier ones of the same submission go in `ExecuteCommandLists` calls of their own, in order, instead of on one list with an enhanced global barrier between them (LarpCeption names device hangs, 0x887A0006, on AMD's copy engine). Other cards, and copies on the graphics queue, are unchanged; on AMD `LARP_COPY_PARALLEL` then takes the one-thread path. |

Second set, being tested (off by default, each read once at start):

| Switch | Default | What it does |
|---|---|---|
| `LARP_PIPELINE_BUDGET_FIX` | on since 1.4.1; `0` turns it off | The half-second a frame may wait for pipelines belongs to the newest frame a wait began in: a recording thread still on an older frame gets none of it and does not start that frame's budget again. Without it, threads on two adjacent frames each found the other's frame in the count and began it anew, so one frame could wait longer than the budget. |
| `LARP_RT_LEAN` | on since 1.4.1; `0` turns it off | The table of bottom-level ray-tracing structures that the top-level builds read is made in one pass, holding each buffer the structures lie in once; and a build call's decoded inputs, instance arrays and build scratch reuse buffers that earlier lists have finished with (up to 32 kept, 64 MB in all) instead of making new ones each call. |
| `LARP_RT_POST_BUILD_SYNC` | on since 1.4.1; `0` turns it off | With `LARP_RT_ENHANCED_BARRIERS` (on by default): the barrier after the ray-tracing builds also waits for the position copies recorded beside them, and on graphics lists orders every shader stage after it (pixel and vertex shaders that read a structure), not compute alone. |

## PR #272 ports (1.3)

From sozialamt's pull request #272 on the public repository (GPL-3.0-or-later; CREDITS.md names each community author
it carried). Ported by hand onto 1.3. Every switch is off by default, to be A/B tested (`scripts/bench-ab.ps1
-Experiment pr272`, a paired bench from the same PR); each is read once at start. Left out: `LARP_SHIFT_CLAMP` and
`LARP_CLAMP_RANGE` (on the breaking list) and the shader clean-up that would drop a buffer clamp the same way, the
PR's bottom-level refit in place (1.3 has its own, `LARP_RT_REFIT` from perf/rt-builds, off), the fast-math float lowering (`LARP_HOST_FLOAT`; the PR withdrew it),
and the PR's defaults that turned switches on (`LARP_VRS`, which lowers the shading rate, among them).

| Switch | What it does |
|---|---|
| `LARP_DXIL_EXACT=1` | More exact clean-up of translated shaders (integer folds and reassociation, shift and mask idioms, compares a value's known bounds decide, boolean selects, cast chains, commutative reuse) and native integer min/max and 24-bit multiplies in the lowering; with `LARP_F16_NATIVE=1` also no rounding of a half that is already exact (GIMZZY's `f16_short`). The same results for every input. Part of the shader cache key: its first run translates every shader again. |
| (no switch) | The ray-tracing build stats are 1.3's own (perf/rt-builds, `crates/larp-gpu/src/rtbuilds.rs`), always on, so the PR's `LARP_RT_BUILD_STATS` switch is not ported: an info line each report counting the host's ray-tracing builds by kind (calls; top levels, bottom levels in full, updates, rehydrates with their prims and MB; fresh, same-shape, same-input and refittable full bottom builds; top levels rebuilt with no bottom level changed; instance table uploads and barriers). In `LARP_CARD_TIMES` runs each kind gets a card zone of its own. |
| `LARP_RT_TOP_BATCH=1` | The top levels of one build call share one upload of the bottom levels' table and one barrier before their instance passes. |
| `LARP_RT_FEWER_BARRIERS=1` | The ray-tracing builds leave out three barriers others cover: the one before a call of top levels alone (not with `LARP_RT_NARROW_BARRIERS`), the one beside the post-build transition, and the last one when no compacted size was copied. |
| `LARP_BARRIER_SUBSUME=1` | A global barrier that another of the same title barrier call covers (every stage and access it orders) is left out, with or without `LARP_BARRIER_DEDUP`. |
| `LARP_SUBMIT_TRIMS=1` | What submissions let go of goes to the reaper thread in batches (one entry a send, not one an object), the reaper with room for 256 MB and 256 batches at normal priority; upload arenas of 32 MB with pieces up to 16 MB; small texture uploads cut from the list's scratch memory instead of an upload buffer each; allocators given back outside their lock. |
| `LARP_COPY_PARALLEL=1` | A submission's large run of copy-queue copies (256 or more after joining) is recorded on up to four threads, the later runs behind a barrier on one more list, all sent in one call. |
| `LARP_OPT_SKIP_UNTOUCHED_LISTS=1` | A title command list with nothing recorded on it (no work, no barrier, no occlusion query) is left out of its submission (Logan, larpcity/larp #1230). |
| `LARP_EARLY_COPY_SIGNAL=1` | The copy queue is signalled right after a submission's small and heap copies, so it starts on them while the rest is prepared (larpcity/larp #1161). |
| `LARP_UNMAP_AFTER_COPIES=1` | Tile unmaps of reserved buffers wait for every copy-queue write sent so far (vanya890, larpcity/larp #2378). |
| `LARP_DRAW_DEDUP=1` | Draw state set again as it stands is not sent again (topology, viewports, scissors, blend factor, stencil reference, depth bounds, shading rate, vertex and index buffers; larpcity/larp #1557), root constants send only the words that changed (gamingwithhomie #1065), and a list's repeated refresh asks skip its lock. |
| `LARP_INDIRECT_CLAMP_FAST=1` | The indirect-argument clamp's compute pass charges a group whose records all fit in one step and counts its diagnostics once a group (eyyun, larpcity/larp #1477 with its saturation fix). |
| `LARP_BIG_CARD_COPIES=1` | Host copies of the game's buffers in the card's memory up to 4 GiB (from 1) and mapped windows up to 8 GiB (from 4), still under the card's budget: for 16-24 GB cards. |
| `LARP_DETILE_LUT=1` | Textures copy a mip outside the tail one 64 KB/4 KB/256 B block at a time with precomputed swizzle tables, rows sharing a 64-byte line copied together (upstream #1716). The same bytes as the row copy (tested); falls back to it when a block lies past the memory given. |
| `LARP_DSP_REAL_FFT=1` | The reverb's transforms run as half-size real FFTs, about half the work, the same output up to float rounding (gamingwithhomie #1824). |
| `LARP_FILES_FAST_DRIVES=0` | On by default since 1.3 (`=0` turns it off). A game path on a drive letter nothing mounted is passed on without taking the drives' lock or converting it (RussianSanta12, #1952). |
| `LARP_DEFER_UNUSED_COMPUTE=1` | The PR's `LARP_PIPELINE_TIERS` is the same change as PR #261, already in 1.3, so it is not a switch of its own: `LARP_DEFER_UNUSED_COMPUTE=1` makes the compute pipelines no earlier run dispatched with in the background after the hold, and the listed pipelines are always queued largest first (a cold first start went from 13.0 to 8.4 min in the PR). 1.3's worker tiers (menu, play, `LARP_PLAY_COMPILERS`) set the worker count. `LARP_PSO_CSV=<file>`: one row per program from the offline `larp translate --pipelines`. |

Also from the PR: modes `3` and `4` of `LARP_RT_FAST_TRACE` (on the breaking list) and the post-build barrier of
`LARP_RT_NARROW_BARRIERS` (both above). On by default, as fixes with nothing to choose: paths on `\\?\` and UNC roots
and drive-root mounts translated correctly (#1952); a destroyed descriptor heap's cached views go with it (#1836); a
slot given back keeps a new owner's resource (#1735); the diagnostics allocator's realloc race (#2537); host lists'
ray-tracing, mesh, depth-bounds, resolve and shading-rate calls without a QueryInterface each time.

## PR #289 ports (1.3)

From Nipeno's pull request #289 on the public repository (GPL-3.0), ported by hand onto 1.3. Both writes in place
are on by default since 1.3 RC4; `=0` turns each off. Each switch is read once at start. They need GPU upload heaps (Windows 11
24H2 or later with Resizable BAR; Windows 11 22H2 and 23H2 have none): without them, or with `LARP_CARD_MAP=off`
or `cvv`, the fed heap and the objects stay in the card's own memory and go up through the copy queue whatever the
switches say.

| Switch | What it does |
|---|---|
| `LARP_HEAP_DIRECT` (on; `=0` off) | The fed graphics heap's card buffer is made in card memory the CPU maps (GPU_UPLOAD), and the game's announcements are written into it in place, with no copy-queue copy for the next submission to wait for. Per 64 KiB stripe, a range is still queued as before while a copy into its stripe has not run, or while the host submission that was first to see its last write in place is running. Writes in place are numbered by the host submission's cut (where `Host::submit` takes the fed heap's copies, on `larp-submit-ahead` with submit-ahead on), so a write reaches exactly the submissions a queued copy would have. Not with `LARP_HEAPFEED_SHARDS`. A line every 5 s: `the fed graphics heap written in place (LARP_HEAP_DIRECT) per frame: ...` (ranges in place, those made while title calls waited for submit-ahead, ranges queued and why). Diagnostics builds: with `LARP_HEAP_CHECK=1` the card buffer is compared with what the feed put there. |
| `LARP_OBJECT_DIRECT` (on; `=0` off) | A buffer object's copy is made in card memory the CPU maps, and the whole object is written there in place at a write lock's close, by the same rule (the object as one stripe); else its upload is queued as before. Its writes go over the bus on the thread that closes the lock (about 14 MB a frame in the PR). A line every 5 s: `buffer objects written in place at their closes (LARP_OBJECT_DIRECT) per frame: ...`. |
| `LARP_CARD_SPLIT=<hash>,<hash>` | With `LARP_CARD_TIMES=1`: the draws of pipelines with one of these programs take a card mark just before and just after the draw call, so the draw's own time (`...: the draw`) stands apart from its preparation and what follows (`...: after the draw`); the first twelve say what ended their stretch. With `LARP_CARD_TIMES=1` alone, the game's copies, barriers, clears, resolves and query resolves and a list close's own work get marks of their own too. |
| `LARP_CPU_SAMPLE_START=<file>` | With `LARP_CPU_SAMPLE`: sampling begins when this file appears (checked four times a second), in place of `LARP_CPU_SAMPLE_FROM`, for unattended runs. |
| `warm+<seconds>s` | In `LARP_INPUT_SCRIPT` files: a step's time counted from when the game gets its input back after "Loading cached pipelines". |

Also from the PR, as fixes: `LARP_UPSCALER=0` leaves the game's own upscaler as `off` does; the on-demand capture's
run length is `LARP_CAPTURE_RUN` (was `LARP_CAPTURE_FRAMES`, which lists frame numbers); stall reports name waits
on the card-work and descriptor-view locks; two per-draw counters no longer write a shared cache line in release
builds.

## Crowd and traffic density (vodka, 1.3.3)

F10's World page has **Crowd density** (`crowd_density`) and **Traffic density** (`traffic_density`): 25%, 50%, 75%
or 100% of the game's own ambient people (walking and in scenes) and vehicles (on the road and parked). The game's
own density settings in its files do not reach it (issue #340). From vodka by skuza-oss (225e47f): the title's five
population density getters (build 1.0.2.1: people at title+0x40580, +0x4ED4F00, +0xE9F40; vehicles at
+0x513F300, +0x4F566A0) are detoured, and what each returns is multiplied by the share. Each getter's first bytes are
compared before its detour; a group whose getters are not all placed stays at the game's own, and the log says which
(`population: <getter> at title+<offset> not placed: ...`). At 100% (the default) nothing is placed: the game runs
as before. A start with either under 100% places them (`population: crowd density 50%, traffic density 100% ...`),
and from then on F10 changes both at once; from 100%, F10's change waits for the next start (RESTART). People and
vehicles a mission places are not scaled.

| Switch | Default | What it does |
|---|---|---|
| `LARP_CROWD_DENSITY=<25-100%>` | the game's (100%) | The crowd density for the run, over settings.ini's: `50%`, `60`, `0.6`; `game` for the game's own. Outside 25% to 100% the variable is not used (said in the log). |
| `LARP_TRAFFIC_DENSITY=<25-100%>` | the game's (100%) | The traffic density for the run, the same way. |

## vodka 0.5.3 ports (1.3.3)

From skuza-oss/vodka v0.5.2 to v0.5.4 (GPL-3.0-or-later), most of them vodka's ports of upstream larp fixes (credited
by larp PR number in CREDITS.md), ported by hand. Each switch is off by default, to be A/B tested, and read once at
start; unset, the old path runs unchanged.

| Switch | What it does |
|---|---|
| `LARP_DLSS_VRAM_RESERVE_MB=<1-2048>` | While DLSS Ray Reconstruction or frame generation is on, on a card whose memory budget is under 13 GiB (8, 10 and 12 GB cards), copies of game memory are placed in the card's memory only up to four fifths of the budget less this many MB; the rest go to the PC's memory. Leaves room for what NGX and Streamline make for themselves, which no pool of ours counts (vodka keeps 512 under 10 GiB). Log: `LARP_DLSS_VRAM_RESERVE_MB=<n>: copies are placed ...`. |
| `LARP_FG_COPIES_FREE_ONLY=1` | Frame generation's copies of the frame's depth and motion vectors (4 pairs taken in turn) are written again only when no list, present or Skodar hold of ours still holds that pair; where every pair is held one more is made, up to 6 (each some 30 to 45 MB at 1440p). Without it a pair is written again 4 frames after it was given, whatever still reads it. Log: `frame generation: every pair of input copies was still held; one more made` (at most twice), `all 6 pairs ... still held` (once). |
| `LARP_RT_UPDATE_CHECK=1` | A game update in place of a ray-tracing structure is recorded only over a structure built with the same build flags (`ALLOW_COMPACTION` aside) and the same geometry (count, types, flags, formats, vertex and index counts, transforms; a top level's instance count); any other is made a full build (D3D12 leaves such an update undefined, and it can remove the device). Counted with the "updates without one" of the ray-tracing report; the first is said: `ray tracing: a title update in place of a structure built with other flags or geometry made a full build`. |
| `LARP_RT_UPDATE_NO_SIZE=1` | An update in place of a ray-tracing structure built with `ALLOW_COMPACTION` asks the card for no compacted size of its own (D3D12 post-build information) unless the game asked for one; a compaction copy is then sized from the full build's size, as the game sizes it. vodka 0.2.2 tied these queries to NVIDIA Xid 109 hangs. |
| `LARP_VIEW_SLACK=1` | A typed or structured buffer view (not a raw window) reaches 4096 bytes past the element count the game gave it, within its host copy (still bounded by it): reads past a console view's count find the bytes there instead of zero. Upstream larp's fix for stale fog and cloud tiles in an open sky; a #309 (black patches) test. Log: `LARP_VIEW_SLACK=1: ...`. |
| `LARP_MERGE_RETRY=1` | Where a merge's write of what the card wrote into game memory fails (the page not writable at that moment), the copy keeps its old bytes there, so the next merge of that range writes them again. Without it the copy takes the card's bytes whether they reached game memory or not, and a failed write is not tried again. A #309 test. |
| `LARP_HEAP_PASS_STAMP_AFTER=1` | The frame's heap pass over the buffer views marks the frame done only after it has asked for every refresh; one recorder a frame claims the pass and the others of that frame go on at once (upstream's fix #5664; its first form held them all); passes of two frames run one after the other, and a pass of an older frame arriving after a newer one finished is skipped. Without it the frame is marked as the pass starts, and a late older frame's pass runs again. A #309 test. |
| `LARP_REPLACE_FALLBACK=1` | A pipeline the card refuses (its root signature or its pipeline state) where a program has a shader replacement is made again with the programs' own translations, so a `shader-replace` folder made for another build (the loader also looks two folders up for one) costs its replacements, not the pipeline's draws. Said once a program: `shader replacement: the host refused a pipeline made with it; the program's own translation is used there`. |

Always on (fixes; no switch): a read lock's close no longer ends the write lock open at the same address of the
write-combined heap (the write's final upload was missed); an async call's completion routine and its queue are taken
before its status is published (the game may free the block or close the queue at once); a queued DirectStorage read
holds its file until it has run; the views heap's table of raw view shifts owns its buffer; a released buffer's copy is
let go after the buffer table's lock; a pipeline stream's shader bytecode is read unaligned; pipeline workers are held
to the PC's installed memory (4 on 16 GB, 6 on 24, 12 on 32, 16 on 64, 24 above, as DirectStorage's workers are;
`LARP_PRELOAD_THREADS` still sets them); and with the Streamline frame generation backend, the out-of-memory warning
from `slDLSSGSetOptions` counts as the options given (they were given again every present), and a refused count of
generated frames is stepped down by one until taken and remembered (`LARP_FG_RESUME=0` turns both off, with the
resume below in "Frame generation, DLAA, MFG Unlocker and mods").

## CPU ports from vodka and Nerr (A/B, 1.3.3)

CPU-side changes found in vodka v0.5.0 (skuza-oss) and Nerr 4.0 r5, ported from the upstream larpcity/larp pull
request where one exists (GPL-3.0-or-later; CREDITS.md names each author). Every switch is off by default and read
once at start; unset, the layer does exactly what it did before. Each one that is on writes a `cpu ports: <switch> last
60 s: ...` line once a minute with its counts, so a run shows that it ran.

| Switch | What it does |
|---|---|
| `LARP_MIPS_SEND_FAST=1` | The mip handles' send (`Host::mips_send`, the `TexMips` place) finds a texture's entry by a map once a send has 96 or more, and records the uploads and card copies in waves: one `ResourceBarrier` call for every barrier of a wave, a new wave only where a texture changes copy state. Same copies in the same order (larpcity #4404). |
| `LARP_MIP_TRIM_FRAME=1` | The kept mip store's look at the card's memory (the `MipsTrim` place) is taken at the first submission of each title frame, not at every submission; the later ones skip the store's lock (larpcity #3035). |
| `LARP_TEX_EARLY=guarded` (or `=2`) | As `LARP_TEX_EARLY=1`, and a texture is made early only while the card has room for one more 64 MB block of the texture heap (`cardmem::may_grow`); without room its drain makes it, as with nothing made early (Nerr 4.0 r5's `make_ahead`). `=1` is unchanged. |
| `LARP_FENCE_WAITONADDRESS=1` | The title's wait for a fence (a spin on the fence's value) looks once, spins 64 times, then sleeps in `WaitOnAddress` (at most 1 ms a time), woken when the layer sets the fence; any other kind of wait runs the title's own. Frees the core the title spins on. Its line counts waits ended at the first look, in the spin, woken and after a timeout, and those left to the title (larpcity #4477, merged upstream). |
| `LARP_LOCK_TRIMS=1` | Small trims of shared locks on the draw path, as one switch: a title texture's host copy, once made, is found without its lock (a write-once mirror); a bind back to a pipeline its list already had skips the list's notes of it (what `LARP_BIND_FAST=1` does); draw and dispatch counts are kept per thread, and the table constant views' counts only where a debug line shows them (vodka). |
| `LARP_MENU_HOLD_CAP=1` | The first-start hold at the menu ("Compiling pipelines") ends when the listed pipelines are queued, 1 to 16 are left and none was made for 90 s: a driver compile that never ends no longer keeps the game at its menu; those left are made beside the game. While the hold is on it says every 30 s how many are left and for how long none was made (Nerr 4.0 r5's bounded startup wait). |
| `LARP_PIPELINE_WAIT_BOOST=1` | A pipeline worker (below normal priority) making a pipeline that a draw or dispatch waits for runs at normal priority until it has made it, then goes back. And the stall watch prints every thread's stack at its first report (20 s without a frame), not only at the second. For the one pipeline make that held a draw for 76 s (#301); after vodka's finding that driver compiler threads below normal priority held list threads for seconds. |
| `LARP_DRIVERCACHE_INDEX=1` | The driver shader cache's looks (`LARP_DRIVER_CACHE_TRIM`, once a minute in the first five minutes) skip each allocation of the address space whole, finding its end in a few dozen queries instead of one per region, ask a mapped view's file name only for views of 4 MB or more, and pause 1 ms every 128 allocations. Each look says how many regions it asked about and how long it took (vodka). |
| `LARP_CONSOLE_INSN_EXPIRE=1` | The console-instruction emulation forgets a remembered "is the next page readable" answer after 4096 uses and asks Windows again, so a page freed or protected meanwhile is not trusted for long (a stability fix, larpcity #4362, merged upstream). |

## Deferred command lists (vodka, A/B, 1.4)

From vodka (skuza-oss, GPL-3.0-or-later), itself larpcity/larp PR #3863 by JonasGMorsch. Off by default; unset or `0`,
the title's threads record their lists exactly as before and no thread is started.

| Switch | What it does |
|---|---|
| `LARP_DEFER_LISTS=1` | The title's list calls only write their arguments down (and copies of what they point at); `larp-list-N` threads of ours make the calls, in order and through the same list methods (barriers and Loom, card marks, copies, queries, value writes, draw state), on lists of ours, while the title records on. A submission waits on the title's thread until its lists are made, then goes on as before with ours in their place: same order, same fences. A call made outside the list (DLSS/FSR dispatch, ray-tracing builds, a readback item's copy) waits for what came before it. The fill noted for a table bind, a root view's size and (with card marks) the title's phase are taken at the call. A global table rewrite keeps draws being made from the tables it writes. Threads: half the processors of the process's affinity mask, at most 8, never all (4 at 8, 2 at 4); placed by `LARP_RECORD_SIDE` as the title's recording threads (their priority and processors), whose work they take. `LARP_DEFER_LISTS_THREADS=<n>` (or vodka's `LARP_THIN_THREADS`) sets the count. With `LARP_GLOBAL_TABLE_LOCKS=64` the global tables take the one lock. Log: `deferred lists: list calls are written down and translated by threads of ours` (`threads`, `usable`, `auto`). |
| `LARP_DEFER_LISTS=auto` | As `1`, and every 60 s it tries ours and the title's threads making the lists, a second each, six pairs, and keeps the one with the better frames (mean, plus half the frame-to-frame change, plus a quarter of the longest frame over the mean; deferring must win most pairs by 3%; windows under 500 draws a frame or of unlike load are not compared; 5 s until the next try after a trial in the menus). Log: `deferred lists (auto): ... translate for the next 60 s` (`ours`, `pairs`, `ours_better_in`, `score_ours_over_titles`). |

## From vodka 0.5.5 (1.4)

Ported from skuza-oss/vodka 0.5.5 (GPL-3.0-or-later; CREDITS.md names each source). Each is off by default unless its
row says otherwise; unset, the layer does what it did before.

| Switch | Default | What it does |
|---|---|---|
| `LARP_GAME_LANGUAGE=<locale>` | Windows' | The language of the game's text and subtitles: `en-US`, `fr-FR`, `de-DE`, `it-IT`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `ru-RU`, `pl-PL`, `ko-KR`, `zh-CN` or `zh-TW` (any locale tag is passed on; `auto`, `default`, `system` or unset: Windows' own). The game is given it where it asks for the user's locale (`GetUserDefaultLocaleName`, XPackage's user locale); one log line says so. settings.ini `game_language`, F10's Display page and the launcher's Settings > Game & Folders > Game language; the variable wins. |
| `LARP_NATIVE_MINIGAME_POINTING=1` | off | Native keyboard and mouse: the mouse points the right stick (a held position, as `MousePointing` actions in bindings.ini do) while the game has given the right stick to a minigame, so a safe's dial (#314) turns without holding Alt. Found from the controls every 100 ms with the mouse captured in the world: a known minigame stick action (`INPUT_LOCKPICK_RIGHT_LR`/`_UD`, the fishing reel's, `INPUT_MINIGAME_ROTATE_RIGHT_STICK_X`/`_Y`) active and enabled, or a camera look action active but disabled by the game (bit 1 of the control's `+0x158`, which `DISABLE_CONTROL_ACTION` clears) with no look action live and another right-stick action active and enabled. One log line each time it switches, with the control's hash. To be tried in game: the safe, hot-wiring, lock picks, fishing, and that the camera turns as before everywhere else. From vodka 0.5.5's native actions. |
| `LARP_WARM_MANIFEST=1\|verify` | off | The warm manifest (`warm-manifest-v1.bin` beside the pipeline blobs): for each listed pipeline made at a start only for its blob (not used by a draw of an earlier run, not asked for yet: under `LARP_WARM=used` and the chunks mostly the quad mask variants no draw asked for), the name of its blob, so that the next start passes it over without translating its shaders or describing it when that blob is on disk. The file holds a hash of everything a name follows from (larp.exe, the translator's key, the shader replacements, the static samplers' places, `d3d12.dll` and `D3D12Core.dll`, and every `LARP_`/`VKD3D_` switch but logging, folders, controls, language and the live ones); another build's file is not read and is written anew. `verify`: each such pipeline is described anyway and an entry naming another blob is warned of (16 at most) and replaced. A pipeline passed over is made as before when a draw asks for it, so a wrong entry costs a compile then, never a picture. The menu's "every queued one is made" line and the drained line count `manifest_skipped`. From vodka 0.5.5, after LarpCity. |
| `LARP_HIDE_PIPELINE_BANNER=1` | off | The "Compiling pipelines" / "Loading cached pipelines" panel across the top of the picture is not shown. The pipelines are made as before and the game is held at its menu until they are; only the panel is left out. Launcher: Settings > Advanced > Pipeline progress. |

## Shader clean-up passes and mesh counts (vodka 0.6.1, on since 1.4.1)

Ported from skuza-oss/vodka 0.6.1 (a3afc7a, GPL-3.0-or-later; CREDITS.md). On by default since 1.4.1; `0` turns each
off. Each changes the translation, so each is part of the shader cache key: the first run with one changed translates
every shader again (precompile with the same switches). With both `0`, the translation is byte for byte what it was in
1.4. Every pass computes the same values and has the same
effects as the program it cleans up; where vodka's form held only for some programs, ours asks for more first (each
pass's comment in `crates/larp-shader/src/emit/bitcode/opt/vodka.rs` says what).

| Switch | What it does |
|---|---|
| `LARP_VODKA_PASSES` | On by default since 1.4.1; `=0` turns it off. Every pass below on top of the clean-up `LARP_SHADER_OPT` gives (with `0`: the default passes, or those of `LARP_SHADER_OPT`'s number). |
| `LARP_SHADER_OPT=<n>` with these bits | One pass at a time, with `LARP_VODKA_PASSES=0` (decimal or `0x` hex; the number is the whole set of passes, so add the default 127: `LARP_SHADER_OPT=4223` is the default and 4096): 4096 a loop of one block that reads one lane's values at a time (`waveReadLaneFirst`) until its own match, the payload made before the loop, is the payload made once; 8192 reads of consecutive dwords of one read-only raw buffer in a block, with no write between and an address that cannot wrap, one read of up to 4 dwords; 16384 the 176-byte interval lookup loop, in compute programs that require waves of 32, shared out over the lanes that run; 32768 a heap handle made the same way in two blocks beside each other, its index alike in every lane, made once in the block above both; 65536 a first-lane read of a value every lane holds alike is the value, and a heap handle whose index every lane holds alike is not marked non-uniform (not one a size query reads); 131072 a raw read of more dwords than are used reads up to the last used one; 262144 a branch to one block both ways is a jump, a block reached by one jump joins the block before it, jumps through empty blocks go on to where they lead; 524288 a two-armed branch whose arms hold a few instructions without an effect runs them in the block above and selects at the join; 1048576 a block reached by one jump alone joins the block before it; 2097152 selects of selects under two conditions are one select under both, and an operation both sides of a select share comes out of it; 4194304 a barrier right after one that covers it, with no memory access between, is left out. (2048 is the heap index guard's, `LARP_HEAP_INDEX_GUARD`.) |
| `LARP_MESH_EXACT` | On by default since 1.4.1; `=0` turns it off (the declared maxima, as in 1.4). Mesh programs give the host their own vertex and primitive counts (the console's allocation request, clamped to the declared maxima) instead of the declared maxima, where the counts are made in the block before the request's branch and every lane runs it once before any output; a lane at or past a count writes no vertex or primitive, and a primitive naming a vertex at or past the vertex count is culled. Other mesh programs keep the maxima. vodka's `report` and `verify` forms are not ported. |

## Fast float translation (vodka 0.6.1, on since 1.4.1)

From skuza-oss/vodka 0.6.1 (GPL-3.0-or-later; CREDITS.md). On by default since 1.4.1; `=0` turns it off. It changes the
translation, so it is part of the shader cache key: the first run with it changed translates every shader again
(precompile with the same switch). With `0`, the translation is byte for byte what it was in 1.4.

| Switch | Default | What it does |
|---|---|---|
| `LARP_FAST_FP` | on since 1.4.1; `0` turns it off | vodka's fast float lowering (its `FAST_FP` and `FAST_MUL_LEGACY`). LLVM `fast` math flags on 32-bit float adds, subtractions, products and quotients, except in what the position, depth, render-target or viewport index, clip and cull outputs are computed from, what a NaN or infinity test reads, quotients, and sums or products of a value that may be an infinity (a reciprocal, `log2`, `exp2`, `rsqrt`); the multiply and add `LARP_FMA_SPLIT` makes keep no flags either. 16-bit float narrowings as one `f32tof16` (rounded as the card likes: toward zero on NVIDIA, where the console rounds to nearest even; the card's own NaN). Float `max`/`min` without the test that orders -0 below +0. `med3` as a clamp where two of its operands are finite constants (`saturate` for 0 and 1), else a median without the NaN rule. Sine and cosine without the exact zero at a half or quarter turn and the sign of a zero angle. A legacy multiply (0 times anything is 0) as a plain product where the program tests no float class and neither factor comes from a quotient, `log2`, `exp2`, `rsqrt` or an infinite constant (vodka's water foam fix); elsewhere as `LARP_LEGACY_MUL` and the other switches give it. Takes the place of `LARP_MINMAX_NONZERO`, `LARP_F16_NATIVE` and `LARP_F16_HOST_ROUND` at those sites. Changes the picture wherever a NaN, an infinity, the sign of a zero or a last bit matters: check water foam, skin and clothing (depth-equal passes), shadows and reflections. vodka's clean-up folds under fast math and its multiply-add contraction are not ported. |

## Alias pool overlaps: water and edge fringes (vodka ports, 1.4.1, off by default)

For purple, blue, red or other coloured fringes and halos along water, shorelines and object edges, and coloured
shadows near water. Both change only where the title's render targets lie in the shared alias pool heap, which is
used on cards whose budget is under 10 GB (`LARP_ALIAS_SHARE=1` uses it on any card, `0` on none); with the pool not
shared they change nothing. Read once at start. Unset, the layout is 1.4's. With either on, each layout writes
`alias pool: ... laid out with the overlap rules switched on` with the pairs split and the overlaps refused. From
vodka (skuza-oss, GPL-3.0-or-later; CREDITS.md names each source).

| Switch | Default | What it does |
|---|---|---|
| `LARP_ALIAS_OVERLAP_LIMIT=1` | off | Two textures of the alias pool that the title gives a common memory page overlap in the shared heap by no more than the bytes they really have in common, scaled to the host copies' sizes. Off, two that share any page may overlap by their whole size, while the title keeps reading the bytes of one that the other does not cover (also across a barrier from the undefined layout); the other's writes then show as bright outlines along water and silhouettes. Can make the pool's heap larger. vodka issue #215, from larpcity/larp #1816 (hasmangreg, ivorycrayon). |
| `LARP_SHORELINE_ALIAS_SPLIT=1` | off | The shoreline pass's RGBA32F texture of unordered access (written by `691c456b95e4519f`, sampled by `ee153b918d4ef2c9`) and the R11G11B10 float render target that the title lays over part of it are never overlapped in part in the shared heap. Each has a host layout of its own that the driver does not show, so the target's writes land on other texels of the RGBA32F texture than on the console: a coloured fringe along shorelines, even where the overlap follows the title's own bytes. A pair the title overlaps whole still shares. vodka PR #443 (rison1337; vodka issues #295, #322). |

To check either: a shoreline with the sun low (dawn or dusk) and the same place at night, with plants, tree trunks and
posts at the water's edge; the camera still for a minute, then a slow pan along the shore. Look for pink, purple, blue,
red or green outlines and halos on the edges against the water and on the sand line. On a card of 10 GB or more, run
with `LARP_ALIAS_SHARE=1`, or the switches have nothing to change.

## Profiling (DILIH port)

`LARP_CPU_SAMPLE=250` (looks a second; off by default) samples every thread
of the process for `LARP_CPU_SAMPLE_SECONDS` (60) from second
`LARP_CPU_SAMPLE_FROM` (120) on, and writes `cpu-sample\cpu-sample-<time>.txt`
in `LARP_CACHE_DIR` (or `LARP_CPU_SAMPLE_OUT=<file>`); the log's
"LARP_CPU_SAMPLE: written to" line names it. `cargo xtask cpu-report <file or
run folder>` makes it a report: functions of every thread together, then by
thread group (larp's threads by name, the title's by where they began), and
the time by larp subsystem (`larp_gpu::host` and so on). larp's functions
are named from its `.pdb` (`--exe` for a copy of the build); the title's code
is listed by image and offset only, and nothing of it is read. The doc of
`crates/larp-gpu/src/cpusample.rs` has the details and the file's format.

## Wait profiler

`LARP_WAIT_PROFILE=1` (off by default) profiles what the title's threads wait for, by the place in the title that
waits (the return address, as an offset in its image), with a line every 5 s over the frames of those 5 s
(`the title's waits (LARP_WAIT_PROFILE), per frame ...`): per place and kind the calls and the milliseconds waited
a frame (threads added up). Kinds: a **fence event** (`WaitForSingleObject(Ex)` on an event the title gave a fence's
`SetEventOnCompletion`: how many fence values ahead it asked, and for those the relay set, how long after the relay
saw the card finish), a **frame event** (origin or another), **another handle** (the title's semaphores, events and
threads), and **`Sleep` loops** (calls from one place under 100 us apart; a loop whose exits come within 200 us of
a fence being set in 80% of cases or more is a memory poll on the fence; the share with a set during the last
sleep is given for the slower polls). Also `GetCompletedValue` polls a frame by caller, and the fence sets a frame,
by the relay and its share. It hooks `WaitForSingleObject(Ex)` as `LARP_WAIT_SPIN_US` does (neither: not hooked).
Works alone or with `LARP_CARD_TIMES=1`. `crates/larp-gpu/src/waitprof.rs`.

## Pipelines the host card refuses

A driver can refuse a translated program's pipeline (`E_INVALIDARG`) that
another card's takes: the log's "host pipeline: refused" line. Seen on a
player's NVIDIA laptop GPU for three 1024-thread compute programs
(`CS_CalcRasterClassificationListCounts` `eae3498e6553afa8`,
`CS_CalcRTClassificationListCounts` `67353810417f6c19`,
`CS_WriteRTClassificationResults` `4e9b58cc637d9272`), which an RTX 5080
takes; minutes later the laptop's device hung.

- At the start the log's "host GPU" line names the card, its driver
  version (NVIDIA's as its tools show it) and whether it has the device
  features the translations use; a card without one of them also gets an
  error line naming it.
- A refused compute pipeline is made once more from the program's
  conservative translation: the same code without its `WaveSize` pin where
  every wave of the card has that size anyway (NVIDIA: 32). The log says it
  loudly, with the program's name, whether that one is taken or not.
- A dispatch of a program still without a pipeline is dropped. From the
  first such drop on, every indirect draw and dispatch has its records
  bounded on the card before they are read (a pass of ours per execution),
  so arguments or counts that program would have written cannot run the card
  until the display driver resets.
- `LARP_D3D12_DRED` (device-removed data: breadcrumbs and page faults in the
  removal report, at some cost): `1` always on, `0` never (and a removal leaves no mark); unset, it is on
  from the start after a run whose device was removed without it until a removal is reported with the data, for
  at most 5 starts (the mark is `dred-next-start` in `<LARP_CACHE_DIR>\pipelines` and holds the starts used; a
  start that does not crash no longer spends it; the log says `crash capture (DRED): on for
  this run because the last crash had no data (start N of at most 5)`).
  Until 1.3.3 the launcher's shader preparation before Play took the mark first, so the game's start never
  had it on; now only the game's run reads it. Since 1.3 a release build
  marks the command trail only where a list's program changes (not at every
  draw); the report reads the commands after a mark as running its program.
- `LARP_REFUSE_PIPELINES=<hash>[:all],...` (a test switch): the listed
  compute programs' pipelines are taken as refused, without asking the
  driver; `:all` refuses the conservative retry too.
- `larp translate --conservative` translates as the retry does
  (`LARP_HOST_MIN_WAVE=32 LARP_HOST_MAX_WAVE=32` for an NVIDIA card).

## First-start pipeline hold (sozialamt, PR #261, 1.3)

After a translator change, a driver update or a fresh cache the game is held at its menu ("Compiling pipelines")
while every compute pipeline and the other pipelines it is held for are compiled. From sozialamt's PR #261:

- **Largest first (on).** The listed pipelines are queued compute first, as before, and within each kind the
  largest programs first, so no long compile starts last and keeps the menu waiting for one pipeline at the end.
- **More workers while the menu waits (on).** While the game is held at its menu for its pipelines, one pipeline
  worker per logical processor (2 to 32; 16 on an 8-core, 16-thread CPU) compiles at once; once the hold is over
  (`pipelines: every queued one is made, the title gets its input`) three quarters of them (2 to 24, 12 there) as
  before, so play keeps its CPU headroom. The start's line `host pipeline workers: started` says `workers` (at the
  menu) and `in_play`. `LARP_THREADS_AUTO=0` keeps the old count at the menu too; `LARP_PRELOAD_THREADS=<n>` (or
  `low`, `medium`, `high`, `max`) sets one count for both. Since 1.3.3 both counts are also held to the PC's installed
  memory, as DirectStorage's workers are: 4 on 16 GB, 6 on 24, 12 on 32, 16 on 64, 24 above (each compile holds some
  400-600 MB); the start's line says `ram_gib`. `LARP_PRELOAD_THREADS` is not held.

| Variable | Default | Effect |
|---|---|---|
| `LARP_DEFER_UNUSED_COMPUTE` | off | `1`: compute pipelines no earlier run dispatched with (not in `used-pipelines.txt`, about half of the 2,682) are made in the background, behind the rest, by at most a quarter of the workers, and the menu is not held for them (the PR's default; its `LARP_HOLD_UNUSED_COMPUTE=1` was the way back). A dispatch that needs one not made yet asks for it ahead of the queue. A first start (no used list) still holds for all. Log: `pipelines: listed compute pipelines no earlier run dispatched with are made in the background` (`deferred`), `pipelines: a deferred compute pipeline was asked for before it was made` (`in_play`, `so_far`; the first 20, then every 50th), `pipelines: a dispatch dropped, its deferred compute pipeline not made yet` (first 10, then every 100th), `pipelines: deferred compute at the end of the hold` and `pipelines: the deferred compute pipelines are made` (totals) |
| `LARP_PRECOMPILE_MEMORY_CAP` | on | On (`0` turns it off): `larp precompile` (Prepare shaders) without `--jobs` runs on at most as many threads as the game's pipeline workers may on this PC's installed memory (4 on 16 GB, 6 on 24, 12 on 32, 16 on 64, 24 above), not on every logical processor: each compile holds some 400-600 MB, and the game's workers ran a 16 GB PC out of memory before they were capped. Fewer threads make a precompile slower on PCs with many processors and little memory. Log: `precompile: workers held to the installed memory's cap (LARP_PRECOMPILE_MEMORY_CAP)` |
| `LARP_HOLD_LARGEST_FIRST` | off | `1`: while the game is held at its menu, the workers take the queued pipelines compute first and the largest programs first, whatever order they were queued in. The listed ones are queued that way already; the game's own creations (all the hold waits for on a start with no lists: a fresh install, its 2,682 compute pipelines) were taken in the game's order, so a long compile could start last and hold the menu alone. Only the order changes. Log: `pipelines: at the menu the queued ones are made compute first, the largest first (LARP_HOLD_LARGEST_FIRST)` |
| `LARP_DXIL_SALT` | off | developer switch: `<text>` adds a salt to every translated program's DXIL (its `llvm.ident`), so neither larp's translation and pipeline caches nor the driver's own shader cache (NVIDIA's DXCache) have anything for it and every pipeline is compiled cold, as on a first start after a translator change; a new value for each cold test run. New cache entries are written beside the old ones (more disk). Not for play |
| `LARP_PSO_CSV` | off | `larp translate --pipelines`: `<file>` gets one CSV row per program (stage, label, DXIL bytes, translation ms, host pipeline creation ms, ok); with `--pipelines` the summary also says the creation ms summed by kind and the process's user and kernel processor time |

## Pipeline chunks (LARP_CHUNKS, on by default)

New in 1.3 (not in 1.2.4). On by default, with the Atlas; `LARP_CHUNKS=0` turns them off.

The first time a run enters a place, the title asks for that place's pipelines at the draw and they are made
then (a hitch, or draws skipped while the workers make them). The chunks learn, by playing, which pipelines are
first asked for in which cell of the world (25 m x 25 m x 8 m, by the player's position read from the title's
globals), and make the pipelines of the cells around the player in the background before the title asks: on
foot 0-50 m at once and 50-100 m lazily, in a vehicle 0-100 m and 100-150 m. Pipelines used everywhere (the
general set) are made at the menu and kept; place-bound ones are released once every place they were seen is
300 m (on foot) or 400 m (in a vehicle) away, and made again on return.

- With the chunks on, the graphics pipelines of the used list (`LARP_WARM=used`, the default: every one an
  earlier run drew, made at the menu and kept for the whole run) are no longer made at the menu: the chunks make
  them by place. Compute pipelines and quad mask variants are made at the menu as before. So the menu's hold is
  shorter and memory no longer grows with every place ever visited, but the first run with the chunks (an empty
  library) makes the world's pipelines at their first draw, and learns them.
- Learned per player, beside the pipeline blobs (`LARP_CACHE_DIR`, `pipelines`): `chunk-pipelines.txt`
  (`cx cy cz key` a line), `chunk-general.txt` (`key reason`), `chunk-last-position.txt`. Nothing of it is
  shipped. Delete them to start learning again.
- The player position is known for the Xbox Series master build only (`larp_game::hooks::PlayerPosition`);
  for another exe the log says so and the chunks stay off.
- Log lines: `pipeline chunks: player` (every 2 s), `pipeline chunks: ahead`, `pipeline chunks: released out of
  range`, `pipeline chunks: general pipelines queued at the menu`, `pipeline chunks: since the start` (every
  30 s: `first_uses_ready`, `first_uses_ahead_not_ready`, `first_uses_not_ahead`, `first_uses_made_otherwise`,
  `draws_skipped_while_made`, `released_out_of_range`, `asked_again_after_release_ready` / `_late`,
  `noted_again`, `general`, `held_ahead`, `private_gb`), `pipelines: a making took long` (100 ms or more).
- Lists beside the library, one run each: `chunk-asks.tsv` (every first ask: where, ready / late / not ahead),
  `chunk-slow.tsv`, and with `LARP_CHUNKS_ACTIVE=1` `chunk-timeline.tsv` and `chunk-usage.tsv`.

| Variable | Default | Effect |
|---|---|---|
| `LARP_CHUNKS` | on | `0` turns the system off (learning, making ahead, release) |
| `LARP_CHUNKS_RELEASE` | on with the chunks | `0` keeps everything made ahead |
| `LARP_PIPELINES_REASK` | off | `1`: a pipeline released out of range and asked for again before it was made ahead is waited for (made from its blob, as under `LARP_PIPELINES_RELEASE`) instead of its draw being skipped, and is held 10 minutes with its place instead of joining the general set for good (also a late re-ask after a release under memory pressure); `chunk-general.txt` is written whole as `key why day misses` and an entry not asked for in 20 runs in a row and 30 days is dropped, at most 20,000 kept (stalest first). The shipped cutscene list's pipelines (`LARP_CUTSCENE_PIPELINES`) stay general and are not written to the file. Log: `pipelines re-ask: ...` once at the start, `pipeline chunks: general pipelines read (pruned: ...)`, and a line a minute when an ask waited (`pipelines re-ask: asked again after an out-of-range release, waited for`: waits, waited_ms, longest_ms, totals) |
| `LARP_CHUNKS_MAX` | 8000 | most pipelines held made ahead at once |
| `LARP_PIPELINES_CAP` | off | Being tested. A bound on the host pipelines held for draws, whatever the PC's RAM (`LARP_PIPELINES_RELEASE` acts only at commit 85% or private bytes 70% of the RAM, which a PC with much RAM may never reach). `1`: 20,000 (about 2.6 GB at 134 KB each); `<n>`: n; `<n>mb`: about n MB; at least 2,000. Every 30 s, while more are held than the cap, the least recently used go down to a tenth under it, at most 2,048 a pass: first those not in the general set, unused 2 minutes and with no known cell within 150 m (250 m in a vehicle), then general ones unused 5 minutes. One asked for again waits for its blob (the draw is not skipped) and no longer joins the general set, so it can go again. Never released: compute pipelines, bakes, quad mask variants. Needs the chunks on. Log: `LARP_PIPELINES_CAP: host pipelines held over the cap` / `back under the cap`; the memory watch's summary adds `cap (LARP_PIPELINES_CAP=N): held H at the last look, released R`; a warning once if a pass over the cap could release nothing |
| `LARP_CHUNKS_ACTIVE` | off | `1`: the first-ask counts and the timeline and usage lists, also with the chunks off (for an A/B) |
| `LARP_CHUNKS_PROBE` | off | `1` writes raw memory words (`chunk-probe.csv`), to find the position field in another exe |
| `LARP_CHUNKS_ATLAS` | on (`1`) | `1`: the Atlas beside the learned library; `only`: the Atlas alone (the library is not read, learned or written; the general set stays); `0` off |

**The Atlas (`LARP_CHUNKS_ATLAS`, on by default since 1.3).** A second source beside the learned library, from the
Atlas package: for every 25 m x 25 m cell (x, y only: every floor of a building is one cell) the material
effects of the map objects placed there, and for every effect the pipeline keys of its passes. The cells in the
player's near and far rings hand those keys to the workers after the library's, so a place never visited is made
ahead too; release keeps what an Atlas cell within 300 m / 400 m still wants. It reads two tables,
`atlas-effects.txt` (`e <effect> <p|s> <key>`) and `atlas-cells.txt` (`c <cx> <cy> <all ids|-> <plain ids|->`):
from the pipeline cache folder (beside the blobs, `<LARP_CACHE_DIR>\pipelines`) if both are there (new tables
tried without a rebuild), else the ones built into larp.exe. They are made from the game's own files with the
package's tools and are never in the repository nor shipped as files: a build with `LARP_ATLAS_DIR` naming the
folder that holds them packs them into the program, compressed (`crates/larp-gpu/build.rs`; set and a table
missing, the build fails; unset, the program has none). The built-in tables fit game build 1.0.2.1 only and are
not used with another exe. One log line names the source, `pipeline chunks: atlas tables: embedded (built
<date>, N effects, M cells)` or `pipeline chunks: atlas tables: from <folder>`; with neither the Atlas stays off
with one log line (`pipeline chunks: no atlas tables`). With it on,
pipelines handed over and never asked for are dropped once 300 m / 400 m from where they were handed over and no
cell in range wants them (`dropped_ahead_out_of_range` in the summary), so they no longer fill
`LARP_CHUNKS_MAX`. A test-only tool writes the cache's keys for the table builder:
`LARP_KEYDUMP_DIR=<cache>\pipelines LARP_KEYDUMP_OUT=<file> cargo test -p larp-gpu --release --lib keydump -- --ignored`.

The package's map viewer (`tools/chunkmap`: HTML and Python) is not in the repository: the asset policy admits
neither. Its tiles are a community map under CC BY 4.0 (CREDITS.md names it).

## Cutscene pipelines and the camera as a place (1.4, on by default)

Two switches, both on by default, for cutscenes that show people, their shadows and hair missing for a moment, or
shots far from the player drawn with things missing.

**`LARP_CUTSCENE_PIPELINES` (on; `=0` off): a shipped list of pipelines made at their creation and kept.** The
pipeline chunks make what lies around the player; a cutscene's characters go where the characters go, and half of
the first uses not made ahead in the owner's and the harness's runs were theirs. Their draws were skipped while a
worker loaded the pipeline: a frame or a few with a blob on disk, seconds in a first session without one. The list's
pipelines are made when the game creates them (with a list: while the menu is held; in a first session: while the
game waits for its render phases, compiled if there is no blob), kept for the whole run, and the chunks count them
general (never released nor dropped for room). The list is keys alone (`key why` a line), made from play, so like
the Atlas tables it is never in the repository nor shipped as a file: `cutscene-pipelines.txt` in the folder
`LARP_ATLAS_DIR` names is packed into larp.exe at build time (`crates/larp-gpu/build.rs`; missing, the build warns
and has none), for game build 1.0.2.1 only. A `cutscene-pipelines.txt` in the pipeline cache folder
(`<LARP_CACHE_DIR>\pipelines`) is read in its place, to try a list without a rebuild. `larp precompile` ranks the
list's pipelines with the used ones (a used-only precompile makes their blobs too). The first list (2026-12-10):
4,324 keys, the cold runs' list from the loading screen into the first mission (1,966) and the character pipelines
of the owner's and the harness's used lists and first asks (2,358); some 0.3 GB of memory by the blobs' size (6.6 GB
for 106,778), about 2 s of the menu's hold with blobs on disk.

**`LARP_CAMERA_PLACES` (on; `=0` off): the camera as a second place, and cinematics told.** The game's camera
position is read once a frame where the upscaler's dispatch reads the camera (DLSS, FSR, or the game's TAA), and the
position thread compares it with the player's: a **cinematic** begins when the camera stands over 80 m from the
player for half a second, or jumps (moves 60 m more than the player between two readings, a cut; a teleport moves
both), and ends after two seconds within 40 m with no jump. Nothing is believed before the camera was once within
40 m of the player. While one runs and the camera is 50 m or more from the player, the chunks make the cells
around the camera ahead as they do the player's, the textures' order keeps what lies near it, and the chunks
release nothing (for 5 minutes at most). Conversations whose cuts move the camera a few metres are not told (the list above covers them).

- Log lines: `cutscene pipelines: made at their creation and kept` (once: keys, source), `cinematic: began` (why,
  camera to player), `cinematic: ended` (seconds, cuts, and in it: `first_uses_ready`, `first_uses_not_ready`,
  `draws_skipped`, `title_waits`, `asked_again_after_release_late`), `cutscene pipelines: since the start` (with the
  chunks' 30 s line: `keys`, `the_titles`, `held`, `general_added`, the list's `first_uses_ready` /
  `_not_ready`, `cinematics`, `cinematic_s`, and the cinematics' first uses, skipped draws, waits and late asks
  summed), `pipeline chunks: ahead` with `why=camera`.
- Capture: every pipeline first asked for while a cinematic runs is written to `cinematic-pipelines.txt` beside
  the pipeline blobs (a third key list beside `used-pipelines.txt` and `quad-pipelines.txt`). To grow the list,
  play or replay cutscenes, then make it anew from the caches and the Atlas's key dump:
  `.\scripts\cutscene-pipelines.ps1 -Caches <cache>\pipelines,... -KeyDump <pipeline-keys-state.tsv> -Out
  $env:LARP_ATLAS_DIR\cutscene-pipelines.txt` (seed: `crates/larp-game/src/early_pipelines`; character pipelines
  by their shader names, `-CharacterPattern`), and build.
- Test (cutscene with no late pipeline): over a `cinematic: began` .. `cinematic: ended` pair,
  `first_uses_not_ready=0`, `draws_skipped=0`, `title_waits=0`, `asked_again_after_release_late=0`; no
  `compiled from scratch in play` and no `waited for its pipeline` hitch line in between.

| Variable | Default | Effect |
|---|---|---|
| `LARP_CUTSCENE_PIPELINES` | on | `0`: the list is not read; its pipelines are made by place or at their first draw as before |
| `LARP_CAMERA_PLACES` | on | `0`: the camera is not read, no cinematic is told, the chunks and textures follow the player alone |

## Atlas mid-layer: streamed textures (off by default, being tested)

New in 1.3. The Atlas's texture side, from the Atlas mid-layer package. A streamed texture is named by its mip
file (the hash of its path) and its index in that file, the same pair across runs and the game's own name for it
in its texture pools, so offline tools can tie what the game streams to the map's materials and places. The
player's position comes from the chunks' thread (with the chunks off, a small thread of its own reads it while
one of these switches is on). With all of them unset nothing here runs and nothing changes.

- Files beside the pipeline blobs (`<LARP_CACHE_DIR>\pipelines`), one run each unless said: `tex-links.tsv`
  (`LARP_TEX_LINKS=1`: each texture's first hand-out and each finer one, with its shape and where the player
  stood), `tex-drops.tsv` (either switch: every kept texture dropped and every one asked for again after its drop),
  `tex-places.tsv` (any `LARP_MIDLAYER_BUDGET` mode: each texture's places, learned across runs; delete it to
  start again). They name game content: keep them local.
- Log lines: `texture links: listed so far` (every 10,000 rows), `mid-layer budget: kept textures dropped [...]`
  (every 30 s: drops and bytes by class, how many were asked for again after their drop, and the A/B's measure
  `again_per_1000_drops`, counted the same way in every mode; `order_ms_*` for `1`, `pick_ms_*`,
  `picks_passed_oldest_over` and `picks_all_near` for `hybrid`), `the layer's memory on the host device` (with
  `LARP_VRAM_LINE=1`).

| Variable | Default | Effect |
|---|---|---|
| `LARP_TEX_LINKS` | off | `1`: lists the streamed textures handed out (`tex-links.tsv`) and the drops (`tex-drops.tsv`); changes nothing the game or the layer does |
| `LARP_MIDLAYER_BUDGET` | `atlas` (since 1.3 RC4) | Which kept mip texture leaves the card when bytes must go (the kept cap or the card's budget; how many bytes leave is unchanged). `0` (or `off`): oldest first, nothing learned or counted (the default before RC4). `age`: oldest first as with `0`, with the places learned and drops and re-reads counted (the A/B's baseline arm). `hybrid`: oldest first, but among the oldest eighth of the kept textures (1 to 64) one whose places are all within 300 m (400 m in a vehicle) of the player or of the point a vehicle is heading to is passed over; all near, the oldest goes. `1`: the package's order over the whole kept list: textures whose every place is beyond that range first, farthest first; then ones with no place yet and textures used everywhere, oldest first; near ones last. In the package's runs `1` caused more re-reads than oldest first (297 against 83 per 1,000 drops): an A/B only. `atlas` (also unset or any other value): the Atlas package's budget v2 (next section) |
| `LARP_MIDLAYER_KEEP` | off (today's cap) | `<MB>`: the kept textures' cap for the A/B, for example a larger kept store on a 12-16 GB card (today's: a 24th of the card's memory target, 128 MB to 1 GB). Same as a `LARP_KEPT_MAX_MB` number, which wins if both are set; the trim to the card's budget still holds |
| `LARP_CHUNKS_LEAD` | on with `LARP_MIDLAYER_BUDGET` | `0`: the budget does not count the point 6 s ahead of a moving vehicle (at most 250 m) as near |
| `LARP_VRAM_LINE` | off | `1`: the layer's card memory line (MB per pool on the card, free space in its heaps, the system's use and budget, what is on the card in no pool) every 30 s at info level, so a release build's log has it |

## Atlas package ports (1.3 RC4: six on by default)

From the Atlas package (Atlas, Mid-Layer, Loom; GPL-3.0-or-later, CREDITS.md), ported onto 1.3 by intent, each behind
its own switch. Since RC4 six are on by default:
`LARP_MIDLAYER_BUDGET` (`atlas` unless set; `=0` the old oldest-first order), `LARP_MIDLAYER_CAP`,
`LARP_DRIVER_CACHE_QUIET`, `LARP_COMPUTE_CHAIN_TEX`, `LARP_SYNC_AFTER_COMPUTE` and `LARP_RT_ENHANCED_BARRIERS`; `=0`
turns each off. `LARP_COMPUTE_CHAIN` alone and `LARP_BARRIER_COALESCE` stay off unless `=1`.

| Switch | What it does |
|---|---|
| `LARP_MIDLAYER_BUDGET=atlas` (default; `=0` off) | Mid-layer budget v2 (its C36, C37, C40): kept textures leave by the map's places first (`atlas-textures.txt`, from the pipeline cache folder or built in from `LARP_ATLAS_DIR`), then places learned in play at fine levels only (`tex-places-v2.tsv`); the keep range doubles per mip level (300 m on foot x 2^first, up to 3); textures kept under 150 frames (unknown ones under 600) are spared; mip files of the general families (`tex-general-pools.txt`) are general; in general and unknown the large fine levels leave before the small base levels; the order is made on the position thread, off the handles' lock, only near the cap. The 30 s budget line gains `atlas_known`, `coarse_not_learned` and `copy_ms_*` |
| `LARP_MIDLAYER_CAP` (on; `=0` off) | The kept textures' cap grows into the card's unused room: the target less what is used besides them, the reserve and a 32nd of the target, at least today's cap (a 24th of the target) and at most a 12th of the target within 256 MB..1 GB; back to today's cap as soon as the card fills. A `LARP_KEPT_MAX_MB` number wins |
| `LARP_DRIVER_CACHE_QUIET` (on; `=0` off) | NVIDIA's driver shader cache views are taken out of the working set only at a quiet time: at the menu once the warm-up let the title go, or from 120 s after the world was first drawn; never during the warm-up or the world's first minutes. The re-trim under memory pressure is not held |
| `LARP_COMPUTE_CHAIN=1` (off) | A title barrier inside a compute chain (only compute dispatches since a barrier that ordered all work, or all shading, for the same after) waits for compute only (SyncBefore COMPUTE_SHADING). Anything else recorded ends the chain |
| `LARP_COMPUTE_CHAIN_TEX` (on; `=0` off) | The same for texture entries whose layout before compute can use (common, generic read, unordered, shader resource), and a call with a broad global entry starts a chain beside texture entries. Turns the chain on by itself |
| `LARP_BARRIER_COALESCE=1` (off) | Back-to-back title barrier calls with nothing between go to the host as one call (identical global entries once; split before a second entry on the same texture) |
| `LARP_SYNC_AFTER_COMPUTE` (on; `=0` off) | Title barriers recorded right before a compute dispatch have a shading-only SyncAfter narrowed to compute; one COMPUTE_SHADING to ALL_SHADING barrier is recorded before the list's next work that is not a dispatch (never on a compute list) |
| `LARP_RT_ENHANCED_BARRIERS` (on; `=0` off) | The ray-tracing builds' barriers on all UAV writes become scoped enhanced barriers: compute and builds before the builds, builds to compute, builds and copies after them, compute to compute at the instance arrays, copies after a size copy only; the one beside the size copy's transition goes. Graphics work in flight is not waited for |

The log says each once at start (the default-on ones: "on by default (=0 turns it off)"); with any of the four barrier switches, `barriers: Loom per frame over the last 30 s`
counts title calls, entries narrowed, calls merged and graphics waits owed.

## Atlas v1.9 ports (1.3.3)

From Atlas v1.9 (ciips/ATLAS 13d4c4c, GPL-3.0-or-later, CREDITS.md), ported by meaning onto 1.3, each behind its own
switch, read once at start. The three below are on by default since 1.3.3; `=0` turns each off, and with all three off larp does what 1.3 does.

| Switch | What it does |
|---|---|
| `LARP_UPLOAD_POOL=0` (on by default) | Mapped upload buffers of 64 KiB to 32 MiB (list texture uploads, the texture events' and pieces' arenas and buffers of their own, mip uploads) are kept once nothing reads them and handed to the next ask of the same power-of-two class (C54, C60): a list's at its reset, an arena when its last upload is retired; each arena retired once per drain. At most 256 MB, 16 a class; above 128 MB, buffers unused 600 frames are let go. Line every 60 s: `upload pool (LARP_UPLOAD_POOL), last 60 s: ...`. The lists' scratch memory (card-mapped) is not pooled. |
| `LARP_INDIRECT_SPLIT=0` (on by default) | The nine screen-tile programs executed in parts (one group per 8x8 tile, or 8 per 16x16 tile for the final gathers) execute only the parts the title's size needs, the larger of its render size and output as its frame reset last said them (C53; e.g. 2560x1440: 1 and 2 parts of 4). The clamp still runs on each, so no executed part passes 65,535 groups; the parts left out are the empty ones. Size not known (the title's own upscaler, a reset under way): all four. |
| `LARP_COPYAHEAD_RW=0` (on by default) | With `LARP_BUFFER_AHEAD` (on): a view write whose range was handed under 2 s ago is told so under a read lock (C55); a full table of notes (32,768) first lets go of those with no live copy handed over 2 s ago, and is cleared only if still full. Ranges are handed again every 2 s as before (their skip while the copy is alive is not taken). |

## Shadow tile balance cap

`LARP_TILE_ALLOC_PATCH=1` (off; 32-lane cards): a console compute program's two tile-list allocations
(`buffer_atomic_add` at offsets 0 and 32 of one buffer) are rewritten so each lane takes its own slot, as
the 64-lane console wave did in one step.

`LARP_TILE_BALANCE_CAP=1` stops `CS_ShadowTileBalanceRTCost`'s loops after
1,024 rounds instead of 4,096 (Darner's default). Off by default: with it, run LA2 showed the sun
shadow in 16 x 16 tile staircases that grew over the run (shorts, railings).

## Lamp shadow atlas layout (A/B)

`LARP_SHADOW_ATLAS_LAYOUT` (on by default, `=0` turns it off; ray-traced local shadows Medium, High or Ultra): the shadow-mask
atlas of the lamp shadows is written and read as `round(63 sqrt(v)) << 2 | min(class, 3)` by every pass
of it, so the tiled lighting's `byte / 255` reads the visibility (the console's `class << 6 | value`
lit shadowed pixels at 25 to 75 %, by their history count). Two translated passes take code rules
(`crates/larp-shader/src/emit/by_hash/shadow_atlas.rs`); the seven replacements of the path take their
`<hash>.compute.atlas.dxil` variants, compiled from `LARP_SHADERS_DIR` `replace-atlas` (local, not in the
repository) into `target/shader-replace`. Off, the variants are not read and the default files keep
their plain-visibility copies. After larpcity/larp PR #3096.

## Ray-tracing picture fixes from zeldapkmn/larp-RT (1.4)

From zeldapkmn/larp-RT (branch `v1.3.0-patched`, commits 60d5d4a16 and bb6e5732e, GPL-3.0-or-later; CREDITS.md).
All on since 1.4; `0` turns each off. Each is read once at start. The two replacement
shader switches read `<hash>.compute.lamp.dxil` / `<hash>.compute.leaf.dxil`, compiled from `LARP_SHADERS_DIR`'s
`replace-lamp` and `replace-leaf` folders (local, not in the repository; the build compiles them when the folders
are there); without the folder those two change nothing.

| Switch | Default | What it does |
|---|---|---|
| `LARP_LAMP_SHADOW_FIX` | on since 1.4; `0` turns it off | Ray-traced lamp (local) shadows, Medium and up: the seven replacements of the shadow atlas path in their `.lamp` variants (made from the `.atlas` ones; read only with `LARP_SHADOW_ATLAS_LAYOUT` on, the default). The atlas holds the visibility itself instead of its square root (soft shadow edges were shown too light, and their ray noise with them); the four trace passes count each list reservation on one ballot (dxc copied a second ballot into both arms of a branch: a wave's last reserved entry kept an older frame's, and every second 8-pixel column of a soft shadow was left undenoised: squares and mosaic in interiors, flickering static at night); the two denoise passes store the mean of their nine samples, not their sum. No effect at Low. |
| `LARP_SUN_LEAF_ALPHA` | on since 1.4; `0` turns it off | Ray-traced sun shadows: the twenty sun shadow trace replacements in their `.leaf` variants (with `sun_leaf_alpha.hlsli`). Leaves and other cut-out surfaces shadow by their texture's alpha instead of as whole triangles, so trees keep their shadow detail; one-sided see-through decals (road markings, tire marks) no longer shadow the surface under them, while two-sided fences and gratings keep their shadows. |
| `LARP_GI_ULTRA_REFLECT_FIX` | on since 1.4; `0` turns it off | Global illumination Ultra's reflections (traced at the screen's resolution there): code rules for the two temporal resolves (`71883e40620a567a`, `34992f2b65a789a5`: their cache of reflection texels made 16 entries a column, with the LDS it takes) and the two spatial filters (`63381c3250b287fa`, `ff6fdf23ce0b9048`: each texel's colour stored at its own pixel, and a group filtering its whole tile in four passes). Against the dark hatched lines every 8 pixels, the multicoloured vertical lines (larpcity/larp #1474), and reflections smeared or ghosting where a texel kept an older frame's colour. Part of those four programs' cache key: only they are translated again when it changes. Below Ultra the picture is meant to stay as it was. |

Not taken from the same commits: its BVH Ultra+ (`bvh_quality` level 4 offered in the settings), GI Ultra's
reflection range guard (larp already has one, `LARP_RT_Q3_NAN_GUARD`), its tile classifier rule as lane pairs (larp
keeps the whole-wave rule, `LARP_LOCAL_SHADOW_CLASSIFIER`), and the rest of bb6e5732e (not ray-tracing picture fixes).

## Replacement shader variants from VODKA and without `precise` (1.4.1)

`LARP_VODKA_SHADERS` is on by default since 1.4.1 (`=0` turns it off); `LARP_FAST_REPLACE` is off by default. With
`LARP_VODKA_SHADERS=0` and `LARP_FAST_REPLACE` unset, the replacements read are those of 1.4. Each is read once at start. The files are
compiled from `LARP_SHADERS_DIR`'s `replace-vodka` and `replace-fast` folders (local, not in the repository; the build
compiles them when the folders are there) into the same `shader-replace` folder as the others; without them these
switches change nothing. A replacement that does not fit the program's translation is refused at its first use and
the translation runs, as for any replacement.

| Switch | Default | What it does |
|---|---|---|
| `LARP_VODKA_SHADERS` | on since 1.4.1; `0` turns it off | Reads `<hash>.compute.vodka.dxil`: nine compute replacements from VODKA 0.6.1 (skuza-oss/vodka; CREDITS.md) for programs larp otherwise runs translated: the screen-space GI probe sampling (`2dc364df5d3278b8`) and its subsurface/translucent tile pass (`940c2635dc1312f4`), the temporal GI resolve (`34fb51b8a0312e82`), the cloud density field (`0908c3a85098c08c`), a fluid projection step (`a25ed0e3d4d521ba`), the material masks (`f0c91b4d2578f5bf`), the water's tile lists (`1aa247ed3653b616`), a radix sort (`b1317a69b11072be`) and the raster classification counts (`eae3498e6553afa8`). The material masks and the subsurface tile pass leave out material branches their author found unused (material ids 11/24/25 and 21/22/29): check those surfaces against `=0` if they look wrong. The log has one `shader replacement: VODKA's` line a file, and `shader replaced` lines naming `.vodka.dxil` when the programs run. |
| `LARP_FAST_REPLACE=1` | off | Reads the `.fast` twin of a replacement where there is one: the same source with every `precise` qualifier taken out, so the shader compiler may reorder and fuse float math. Made for the ray-traced shadow, reflection and GI tracing replacements (the plain ones and their `.atlas`, `.lamp` and `.leaf` variants, each with a twin of its own such as `<hash>.compute.lamp.fast.dxil`), so it goes with whichever of those `LARP_SHADOW_ATLAS_LAYOUT`, `LARP_LAMP_SHADOW_FIX` and `LARP_SUN_LEAF_ALPHA` choose. The particle light atlas (`2561af9577c47289`), the tiled cascade shadows (`191ecaed66eea3b1`), the shadow atlas writers that trace nothing, the pixel replacements and the other compute ones keep `precise` (no twin). Picture risk: small float differences, shadow acne or NaN specks. The start line `the .fast twins ... taken` gives the count. |

## Periodic frame reset (A/B)

`LARP_FRAME_RESET_MINUTES=<n>` (off; 1 to 600): every `n` minutes of play the title's frame reset is
asked for (`g_frame_reset_request`, as an upscaler change asks for it), with no setting changed: the
render thread gives its alias pool back and makes its targets, pools and passes again
(`crates/larp-gpu/src/periodic_reset.rs`). Soft shadows above Low draw 16 x 16 blocks that grow over a
session and go when the setting is changed, which runs this reset; this tells whether what grows is
state the reset makes again, and works round it meanwhile. Each reset is a hitch. Soft shadows left at default
run at larp's Low (see Console defaults).

## Older cards (GeForce GTX 10)

At the start the log's `host GPU` line has the card's features and a warning follows for each
one it lacks. A GTX 1080 Ti (Pascal) lacks mesh shaders
(every mesh draw is dropped: most of the world is not drawn yet), ray tracing tier 1.1 (host
ray tracing is off and the ray-traced programs are not run; `LARP_SOFTWARE_RT=1` walks the
game's own structures in software instead, slowly and untested), barycentrics and a pixel program's stencil reference output (programs that
need them are not run), GPU upload heaps and DLSS (FSR upscales instead, also where DLSS was
asked for). Not tested on such a card. `LARP_PRETEND_GPU=pascal` hides those features of a
newer card, and holds its memory budget to 10,496 MB, to try the same paths on it.

## Ports from larpcity/larp and nerr-kodachrome (1.3.3)

From larpcity/larp's main branch and nerr-kodachrome's patches (GPL-3.0-or-later; CREDITS.md names each). The first
three are fixes, on by default; the others are off by default, to be A/B tested. Each is read once at start.

| Switch | Default | What it does |
|---|---|---|
| `LARP_RT_COUNTS=host` | card | The ray-tracing counts buffer (the translated sites' counters, the instance misses and the replacements' position counters, root UAV u252) is made in the card's memory, which the CPU never reads, so the shaders' atomic adds do not cross the bus. `host` makes it in system memory the CPU maps, as before 1.4. Diagnostics builds always keep it there (their report reads it). A replacement source that tests `LARP_RT_COUNTS` is also compiled with `-DLARP_RT_COUNTS=1` into `shader-replace\rt-counts\`, which only a diagnostics build loads. |
| `LARP_PRESENT_FAST=0` | on | Turns off the short way for the present's own list (`host/presentfast.rs`): a list that holds none of the title's work (no steps, writes, read-backs, card copies, fills, open buffer objects or structure use; the present's never does) skips the write-watch asking and the texture, small, fed-heap, piece, tile and card-copy sends, which the next title submission makes ahead of its own lists anyway. Kept: the sweep and its 5 s settle, the submission's number, the object uploads, the fed heap's cut, the order behind the copy queue and the compute flights it touches. |
| (no switch) | on | The pipeline blobs' folder hashes the card's vendor, device, subsystem and revision IDs as Windows' device path states them, not as DXGI reports them (the MFG Unlocker's GPU name override changes DXGI's device ID from its second start). Where the path states no ID, DXGI's is used. A card whose IDs nobody overrides keeps its folder; when the two differ, the log says so once. |
| `LARP_MIP_RETIRE_ONCE=1` | off | The mip handles' and the texture events' drains retire each upload buffer once (many uploads are cut from one 32 MiB arena), counted once by its bytes, and gather the shown handles' slots under one lock of the texture registry. |
| `LARP_CARD_DIRTY_LOCKFREE=1` | off | A submission looks at the copies in the card's memory (`shadow::card_dirty`, which locks the list of them and two locks of each) only when one was changed since the last look or a send's note may still be needed by a fetch; every 256th quiet look is made anyway. |
| `LARP_DESC_SWEEP_OUTSIDE=1` | off | The staged views' sweep (every 4 frames) runs before a submission takes the submission lock instead of under it. What it frees waits for its own order of live lists either way. |
| `LARP_REFLEX_FG_NOSLEEP=1` | off | While frame generation makes frames, the Reflex sleep before each game tick is left out; the mode and the markers stay. Smoother frame generation when the card is behind, about one game frame more input lag. Test with frame generation on. |
| `LARP_MENU_PREMAKE=1` | off | Graphics pipelines that are a pass over the screen or a bake (whose draws wait while they are made, unlike ordinary draws) are made at the menu and kept, from the whole list of earlier runs, used before or not, and at their creation in play; with `LARP_CHUNKS` too. The listed pipelines' line says how many ("premade"). More menu time and memory. |
| `LARP_DRIVER_CACHE_AT_MENU=1` | off | Once, at the first graphics pipeline created from its blob at the menu, the same pipeline is also compiled without it and let go, so the driver opens its own disk cache (NVIDIA's DXCache) there and not at a creation in play. About 2 s more at the menu, once. |
| `LARP_GEOMETRY_CHUNK_MB=1` | 4 | The geometry buffers' memory is mapped in 1 MiB chunks instead of 4 MiB: less card memory held beyond the live pieces, more tile mappings on the graphics queue. |

Not ported: larpcity/larp #936 (small fed-heap writes coalesced): `LARP_HEAP_DIRECT`
writes the fed heap in place. #4178 and #5664 (the heap pass's spans cached and
its frame gate): the cached spans and unchanged slots are `LARP_FAST_HEAP_PASS=1` and `LARP_PICKS_SAME=1` here
already, and the frame gate goes with the #5504 port.

## ATLAS ports (dilih-stable 1.4.1)

From the ATLAS package (ciips/ATLAS, GPL-3.0-or-later; its Loom layer and Shader D2 passes), ported onto 1.4 by
WhoTookCiips (CREDITS.md). Every switch is read once at start. `LARP_RT_PARALLEL_BUILDS`, `LARP_DEEP_BARRIERS`,
`LARP_SHADER_D2` and `LARP_WDDM_BATCH` are on by default since 1.4.1 (`=0` turns each off); the others are off by
default, and with them unset nothing changes. The
barrier pieces from 1.2 (`LARP_NARROW_INDIRECT`, `LARP_CLAMP_WAIT_NARROW`, `LARP_SYNC_AFTER_COPY`) and the
counters are in their own sections below.

| Switch | What it does |
|---|---|
| `LARP_RT_PARALLEL_BUILDS` | (on since 1.4.1, `0` turns it off; with `LARP_RT_ENHANCED_BARRIERS`) The global barrier after a build call of one level (bottom levels alone or top levels alone, no compacted size copied on the card) is held on the list with the address ranges its builds wrote (structures and scratch). The next such call of the same level with ranges that meet none of them and nothing recorded between leaves out its barrier before the builds, so both calls' builds run side by side. The held barrier is recorded before any title call that records work, a title barrier, a wait of the layer's own, a structure copy, a call of the other level or with ranges that meet, and the list's close (`crates/larp-gpu/src/barriers/rtpar.rs`); it has the syncs of the barrier it stands for (with `LARP_RT_POST_BUILD_SYNC`, on by default: the position copies' compute writes before, every shader stage after on a direct list). Its post-build buffer then takes no transitions (promoted from common at the builds' write). Line every 30 s with the Loom line: `LARP_RT_PARALLEL_BUILDS per frame` (overlapped bottom and top calls, calls with nothing held, of the other level, with ranges met). The Atlas package's Loom C50A/C65A/C66/C67A. Check ray-traced shadows and reflections on moving cars and people. |
| `LARP_ENTRY_CACHE=1` | (off) A walk of a table's list keeps the entries it found from a record (a staged view's slot or the null slot, bytes' place, constants read in place) in a two-way cache of 512 by record and view kind on the title list's state; the same record in another slot or table of the same host list, live staging, heap and staging moves takes its word from there, as its lasting allows at the counts now (`crates/larp-gpu/src/draw/entrycache.rs`). A slot of the list's own is never cached. Line every 30 s: `LARP_ENTRY_CACHE per frame` (entries, carried, from the cache, bytes' places, walked anew). The Atlas package's Loom C61. |
| `LARP_DEEP_BARRIERS` | (on since 1.4.1, `0` turns it off) Three narrowings of the title's barriers on top of Loom (`crates/larp-gpu/src/barriers/deep.rs`): a global entry Loom buffers that a wider buffered one covers in both syncs and both accesses is left out (split barriers and no-access ones only when identical); before a dispatch, a texture entry into GENERIC_READ after shading stages and the host's copy stage gets SyncAfter COMPUTE_SHADING with the copy stage kept, its graphics read owed as Loom's own narrowing does (with `LARP_SYNC_AFTER_COMPUTE`); a title call's texture entry from read-only accesses to read-only accesses in one layout (no discard) is left out, and SyncBefore of one leaving a render target or depth write that names all work or all shading becomes the render target or depth stage. The Atlas package's Loom C46 and C51A/C51B. Check for flicker or missing effects. |
| `LARP_COPY_BATCH_BARRIERS=1` | (off) The wait after a copy of the layer's (copy stage to all work) is held in Loom's buffer of the list instead of recorded (`crates/larp-gpu/src/barriers/copybatch.rs`); when the next thing on the list is the wait before another copy of the layer's, the two become one copy-to-copy barrier (copy reads and writes on both sides); anything else records the held wait first, as Loom does for the title's barriers. Needs Loom's buffering (on by default with `LARP_SYNC_AFTER_COMPUTE`). A line every 30 s says how many per frame. The Atlas package's Loom C56. Check for corrupted or flickering textures. |
| `LARP_SHADER_D2` | (on since 1.4.1, `0` turns it off) Five more clean-up passes over the translated DXIL (`crates/larp-shader/src/emit/bitcode/d2.rs`): group barriers a shader does not need left out or narrowed (and adjacent ones merged), LDS bounds checks a proven index range makes true left out, wave operations on wave-uniform values folded, descriptor and address work hoisted out of loops (capped for occupancy) and adjacent scalar SRV loads merged, adjacent memory fences coalesced. Part of the translation (in the shader cache's key): turning it on or off translates every pipeline again. The Atlas package's C47/C64/C65B (after VIKit), with two fixes for 1.4: a group sync left with no fence keeps group shared memory's (DXIL needs one), and a first-lane read a heap handle's index is made of is kept. Check for missing or wrong effects. |
| `LARP_WDDM_BATCH` | (on since 1.4.1, `0` turns it off) The lists of the layer's own that the texture events close for the graphics queue each submission (the mip handles' copies and the texture events' uploads) go to the queue in one `ExecuteCommandLists` call at the end of the texture events' drain, in their order, instead of one call each (`crates/larp-gpu/src/host/preludes.rs`). Line every 30 s: `LARP_WDDM_BATCH: ... calls a frame left out`. The Atlas package's Loom C63, narrowed (the title objects' uploads and the prepend onto the title's submission are left out). |
| `LARP_RECORD_PACK=1` | (off) Two recording savings (`crates/larp-gpu/src/draw/iacache.rs`): a draw's vertex and index buffer views that are the same as those last set on the host list are not set again (forgotten where the host list loses the title's state, at a reset or the tables' end, on another list, after the rectangle expansion); a staged view kept by address and not met by a change is found under its map's read lock instead of the write lock (`descriptor/stage.rs`; the maps are read-write locks either way). The Atlas package's C48. |
| `LARP_RETIRE_BUCKETS=1` | (off) Objects let go while a submission may still use them wait in one bucket per submission number instead of one list (`crates/larp-gpu/src/host/retirebuckets.rs`): each drain (every submission) takes only the finished buckets from the front instead of taking the whole list and splitting it with the lock held while the title's threads wait to retire. Same order out (by submission, ties by arrival). The objects line then says the drains' lock hold and the retiring threads' lock waits. The Atlas package's C11 (after Darner #274). |
| `LARP_SKIP_EMPTY_WORK=1` | (off) A dispatch with a zero group count, a mesh dispatch of no groups, a draw of no vertices, indices or instances and an indirect execution of at most no commands return at once, before their pipeline, tables and barriers are set (`crates/larp-gpu/src/draw/emptywork.rs`); what was set stays owed to the next call. A line every 30 s says how many per frame. The Atlas package's Loom C52. |
| `LARP_ROOT_SIG_DEDUP=1` | (off) Host pipelines whose root signatures serialize to the same bytes share one `ID3D12RootSignature` (`crates/larp-gpu/src/pipeline/rootsigs.rs`), so a draw or dispatch moving between them sets no root signature again and keeps the root arguments sent; the shader-visible heaps are set from an array on the stack. Line every 30 s while new ones come: root signatures made and taken again since the start. The Atlas package's Loom C59A/C59C (its C59B is `LARP_DRAW_DEDUP`). |
| `LARP_VRS_CACHE=1` | (off) A shading rate image bound again on the same list, not used in a write state since (a count on its texture, `HostList::uses`), at the same scale, binds the downsample already made from it on that list: no barriers, heap sets or dispatch (`crates/larp-gpu/src/vrs.rs`); unbinding with none bound is left out. A line every 30 s says how many per frame. The Atlas package's Loom C57. Check for wrong shading-rate blocks. |
| `LARP_CARD_COMPARE_RUNS=1` | (off) In the compare of host copies in the card's memory, the spans of one buffer whose pieces meet or touch are compared by one dispatch over their joined pieces and share flag slots, instead of a dispatch and slots per span. Atlas Loom C69 (from larpcity/larp PR #3392). |
| `LARP_SCOPED_DIFFERS_BARRIER=1` | (off) In the compare of host copies in the card's memory, the UAV barrier between the compares and the in-flight fetch names the flags buffer they share instead of every UAV (`crates/larp-gpu/src/host/scopedbarrier.rs`). The Atlas package's Loom C69B. |

## Drive bench (the standard bench route)

`LARP_DRIVE_BENCH=1` (off by default: nothing is installed) plays the game for you: Enter through the menus, the clock
frozen at 12:00, a warp to a fixed start, then a noclip fly round a fixed 4,698.6 m loop at 20 m/s, with the lap
times in `tp-log.txt` and every frame of the fly in `frames.csv`. `drive_score.py` (on the dev branch `1.4-atlas`; the file policy takes no Python) scores one run or an A/B.
One build of the game only: every address is checked first, and on another build it stops with a `STOP:` line and
writes nothing. All of it, with the output files and how to score them: docs/DRIVE-BENCH.md.

| Switch | What it does |
|---|---|
| `LARP_DRIVE_BENCH=1` | Turns the bench on. Read once at start. |
| `LARP_DRIVE_LAPS=<n>` | Laps of the loop, 1-100 (default 2). |
| `LARP_DRIVE_SPEED=<m/s>` | Speed in metres a second of real time (default 20). |
| `LARP_DRIVE_STEP=<m>` | A fixed number of metres a frame instead of a speed (a frame-locked route). |
| `LARP_DRIVE_UP=<m>` | Metres above the road during the fly (default 6). |
| `LARP_DRIVE_SETTLE=<s>` | Seconds at the start point before the fly (default 60). |
| `LARP_DRIVE_TAPS=0` | No short W/S taps every 5 s during the fly (they keep the player awake; on by default). |
| `LARP_DRIVE_BOOT=<s>` | Seconds allowed to reach the world before giving up (default 600). |
| `LARP_DRIVE_GOD=1` | Stop the fly at once if a death or respawn is seen (damage itself is not blocked). |
| `LARP_DRIVE_DIR=<folder>` | Output folder (default: the folder of `LARP_DRIVE_DONE`). |
| `LARP_DRIVE_DONE=<file>` | File written at the end, with the reason (finished, or a `STOP:` line). |

## Barrier and drain counters (from 1.2, measuring only)

Off by default; with all of them off nothing changes but one relaxed load per counted call. From 1.2's C15-C31,
fitted to 1.4's barrier code (`crates/larp-gpu/src/drains.rs`, `barriers/drainmap.rs`, `draw/drainsbind.rs`,
`drains/hooks.rs`). Lines every 30 s, per frame. Use them with the drive bench (docs/DRIVE-BENCH.md).

| Switch | What it does |
|---|---|
| `LARP_DRAIN_COUNT=1` | What may drain the card: the title's `Barrier` calls and their global and texture entries, its full waits, the layer's own waits (copies, the clamp), graphics/compute switches inside a list, view heap, root signature and pipeline sets, mesh switches, indirect draws and dispatches, Loom's narrowings (chain, coalesced, sync after), and per host queue lists, submits, draws and dispatches (`gpu drains:`); the compute segments between draws and how many draws follow before a wait for compute (`gpu compute segments:`); title calls whose every entry is UAV to UAV with no store since (`gpu barrier bits:`). |
| `LARP_BARRIER_NEED=1` | With the counter: whether each title barrier orders anything the list's draws and dispatches touched since the last broad barrier (`gpu barrier need:`). |
| `LARP_BARRIER_TAGS=1` | With the counter: the barrier map. Each barrier counted under the last pipeline that could store before it and the first that runs after it, with its scopes, targets (buffer sizes, textures by `mip:`/`tex:` identity), the player's cell and cross-queue waits. Costs a lock per barrier call: CPU numbers of such a run are not comparable. |
| `LARP_BARRIER_TAGS_FILE=<path>` | Where the map is written every 30 s (tab-separated, plus `-pairs.tsv`, `-scopes.tsv` and the other tables beside it). |

## Barrier pieces from 1.2

Three parts of 1.2's Loom that 1.4's has no counterpart for (`crates/larp-gpu/src/barriers/clampwait.rs`).
`LARP_NARROW_INDIRECT` is on by default since 1.4.1 (`=0` turns it off); the other two are off by default.

| Switch | What it does |
|---|---|
| `LARP_NARROW_INDIRECT` | (1.2's C24; on since 1.4.1, `0` turns it off) The title's barriers that order execute-indirect keep their own scopes (not widened to compute shading and shader resource for the indirect clamp), so later compute dispatches do not wait on them; the clamp waits for its own read of the record before it runs. |
| `LARP_CLAMP_WAIT_NARROW=1` | (1.2's C51C, with `LARP_NARROW_INDIRECT`) That wait names what can write a record before it (compute, copies, UAV clears) instead of all work. |
| `LARP_SYNC_AFTER_COPY=1` | (1.2's C67B, with `LARP_SYNC_AFTER_COMPUTE`) A buffered global barrier right before a dispatch whose SyncAfter is shading and copy, read by compute or copies, is narrowed to compute shading and copy, the graphics side owed as for shading alone; the clamp's wait flushes buffered barriers as before a dispatch. |

## Live switches (bench A/B in one run, 1.4)

`LARP_LIVE_FILE=<path>` (unset by default: nothing changes) names a file of lines `LARP_NAME=value` that larp
reads again every second while the game runs, so a bench can flip a switch mid-run and measure A, B, A, B... in one
run instead of one restart per arm. A change takes effect at the next present (between frames). A switch the file does
not name reads its environment (or its default) again; blank lines and lines starting `#` are skipped. Each change
writes one line, e.g. `live switch: LARP_LOCK_TRIMS 0 -> 1 at 2026-12-11T10:00:00.000Z` (target `larp_core::live`;
a value from the environment is marked `(env)`); a name that is not live, or a value a switch does not take, is
warned about once and skipped. Reading a live switch costs one atomic load. The bench harness drives it with
`larp_run.py run --set live="A:;B:LARP_LOCK_TRIMS=1" --set live_every_s=60` and grades it with
`larp/live_grade.py <run folder>`.

| Switch | What it does |
|---|---|
| `LARP_LIVE_TIME_RESET=1` | With a live file, the game's clock goes back to the session's start time at every arm flip (each new text of the file, in force at the same frame as the switches), so the lighting does not drift between arms (a 30-minute session runs about 6 game hours). The start time is the clock read at the first flip, hour, minute and second; the reset is the game's own clock set, the one F10's Time of day uses (1.0.2.1 only). Each reset logs `live: clock reset to HH:MM (arm flip)`; on another build, or a clock that does not read as a time, it says so once and leaves the clock alone. Read once at start; off by default. `perf60\liverun.sh`'s `runlive` sets it. |

Live (safe to flip at a frame boundary): `LARP_LOCK_TRIMS`, `LARP_FENCE_WAITONADDRESS`, `LARP_MIPS_SEND_FAST`,
`LARP_MIP_TRIM_FRAME`, `LARP_CARD_DIRTY_LOCKFREE`, `LARP_DESC_SWEEP_OUTSIDE`, `LARP_PRESENT_FAST`, `LARP_MERGE_RETRY`,
`LARP_HEAP_PASS_STAMP_AFTER`, `LARP_RT_UPDATE_CHECK`, `LARP_RT_UPDATE_NO_SIZE`, `LARP_UPLOAD_POOL`,
`LARP_INDIRECT_SPLIT`, `LARP_COPYAHEAD_RW`, `LARP_TEX_AHEAD`, `LARP_TEX_EARLY` (`0`, `1` or `guarded`),
`LARP_MIP_RETIRE_ONCE`, `LARP_FG_COPIES_FREE_ONLY`, `LARP_PIPELINE_WAIT_BOOST`. How each stays right across a flip:

- `LARP_LOCK_TRIMS`: the lock-free mirror of a texture's host copy is written once, from the locked copy, and only read
  with the switch on; the draw counts are summed over both ways; a pipeline bind noted again after a flip only keeps
  the pipeline in its list twice.
- `LARP_FENCE_WAITONADDRESS`: with a live file the title's fence wait is detoured at start whatever the switch says;
  while it is off the detour calls the title's own wait. A wait asleep when it goes off ends at its 1 ms timeout.
- `LARP_CARD_DIRTY_LOCKFREE`: the change flag and the newest send noted are kept with the switch off too.
- `LARP_UPLOAD_POOL`: a buffer remembers whether it came from the pool; with the pool off one let go is freed, and
  what the pool kept is freed within a second.
- `LARP_TEX_EARLY`: the switch decides only whether a texture is given to be made early; once any was, textures made
  early are taken, drained and retired whatever it says now.
- `LARP_RT_UPDATE_CHECK`: a structure built while it was off has no build noted and is updated unchecked until its
  next build.
- `LARP_FG_COPIES_FREE_ONLY`: off again, pairs of input copies made past three stay unused until the copies are made
  anew.
- The rest decide each submission, send, merge, dispatch, list or wait whole, or keep their own per-way state (the
  heap pass's last frame, the mip store's last trimmed frame), so a flip at most does one pass or look more.

Not live (set up at start, or what they make stays): thread pools and their binding (`LARP_CORES`, the worker
counts), made when the game starts; `LARP_GEOMETRY_CHUNK_MB`, the geometry buffers' mapping granule, fixed when they
are reserved; `LARP_MENU_PREMAKE` and `LARP_DRIVER_CACHE_AT_MENU`, which act at the menu; `LARP_RT_COUNTS`, where the
counts buffer is made, and the replacement shaders compiled for it; `LARP_CARD_MAP` and `LARP_CVV_FALLBACK`, the
heaps every mapped buffer is made in; `LARP_STAGE_WINDOWS`, buffer windows with a side made in the card's memory;
`LARP_DEFER_LISTS`, lists whose recording was put off; the shader translation switches, whose output is cached by
program; `LARP_VIEW_SLACK`, views kept in the heaps as they were made; `LARP_DLSS_VRAM_RESERVE_MB`, copies kept where
they were placed (an arm would measure the placements of the one before). Every switch not listed above is not live.

## Shader translator changes (sozialamt, PRs #353-#356, 1.4, off by default)

From sozialamt's pull requests #353 to #356 on the public repository (GPL-3.0-or-later; CREDITS.md). Each changes
the translation, so each is part of the shader cache key: the first run with one set translates every shader again
(precompile with the same switches). Unset, the translation is byte for byte what it was.

| Switch | What it does |
|---|---|
| `LARP_F16_HOST_ROUND=1` | 16-bit float results rounded to nearest even are narrowed by the card's own conversion (SM 6.2 `fptrunc` to `half`), the console's NaN put back by a select, instead of the integer emulation; toward-zero narrowings keep the emulation. D3D does not fix how that conversion rounds, so it is exact only on a card and driver where `f16host_tests` passes (all 2^32 f32 in each denormal mode; RTX 4090, driver 621.47, in the PR). Needs native 16-bit shader operations (`Native16BitShaderOpsSupported`): on a card without them pipelines fail to build. For CS f8425d3c (packed f16). |
| `LARP_SMEM_VEC` (**on since 1.4**; `0` turns it off) | Multi-dword scalar buffer loads (`s_buffer_load_dwordx2/x4/x8/x16`: a table's or the view heap's buffer, a table's constants at a computed offset) and global loads (`global_load_dwordx2/x3/x4`) become one `rawBufferLoad` of up to four dwords each instead of one load (and its offset sum and wrap test) per dword. The same per-dword bounds checks (D3D checks each 32-bit component of a raw load); one difference at offsets within 12 bytes of 2^32 (an index below 0), where the console reads nothing either way. For mesh CS df4b2c77 and 89a62261, PS a9a0b814. |
| `LARP_EXCHANGE_OPT` (**on since 1.4**; `0` turns it off) | Fewer group barriers in compute programs whose console waves of 64 run as two host waves of 32 that exchange through LDS: a guarded `v_readfirstlane_b32` and `active_f64_sum` exchange both their dwords in one round (one barrier pair, not two), and each exchange (and each `gone` answer) gets LDS dwords of its own (at most 8 KiB of LDS in all; past that, the shared ones), so the barrier after its reads is left out where every way from there back to its store passes another group barrier. Grows such a program's LDS (within the 8 KiB). For CS 191ecaed (59 -> 26 barriers) and eae3498e (24 -> 15). |
| `LARP_LDS_ONE_HALF` (**on since 1.4**; `0` turns it off) | In compute programs whose console waves of 64 run as two host waves of 32 that meet (a group barrier) before each LDS access, the meeting before an LDS write is left out where every LDS access since the last meeting kept in that block, this write too, runs only in lanes of one half of the console wave (its guard or its block holds only for lanes 0-31, or only for 32-63, of every console wave, by a compare of the thread id with a constant). The other half touched no LDS since they met. Reads keep their meetings. For a group's LDS cleared by its thread 0 (CS 4e9b58cc: 404 -> 4 meetings, 67353810: 405 -> 5). |

Which programs a switch changes: `larp translate --list` with `LARP_LIST_DXIL_DIGEST=1` prints each translated
program's DXIL digest and size (`dxil <digest> <n> bytes`); two runs, one with the switch, compared by label.

## Tester package

`scripts\package-testers.ps1` makes the package for testers,
`dilih-stable-<version>.zip` with one top folder `dilih-stable` (1.4's layout,
`scripts\package-layout.ps1`): `dilih-stable.exe` (the launcher), `README.txt`
(`package\README.txt`: one screen, the quick start and where things live),
`CHANGELOG.md`, `CREDITS.md`, `LICENSE` (GPL-3.0 wants the licence with the
program; it stays at the top), `guides\` (`package\guides`: seven user
guides, plain text), `data\7952987A\settings.ini` (`package\data`: the
default settings a new install's data folder starts with; never saves) and `bin\`:
`larp.exe` and its runtime, `bindings.ini`, `BUILD.txt` (commit, date, what is
in it), `SOURCE-OFFER.txt` (GPL-3.0 section 6(b): the package holds no source)
and `licenses\` (`package\bin\licenses`: the runtime's official licence texts;
`SOURCES.txt` names where each came from). It writes a folder and its `.zip`
outside the repository (default `%USERPROFILE%\larp-packages`) and uploads
nothing. CNF's no-launcher scripts (`configure.cmd`, `series-x.cmd`,
`series-s.cmd`, `options.ini`, `bin\launch.ps1`, `bin\configure.ps1`) and
`HOW-TO-PLAY.txt` were dropped in 1.4. `scripts\test-package-layout.ps1`
(run by `scripts\test-launcher.ps1`) checks the allowlist on a made-up
package.

```powershell
$env:LARP_SHADERS_DIR = 'C:/path/to/larp-shaders'
.\scripts\package-testers.ps1 -Branch dilih-stable [-Commit <rev>]
```

- The build is a clean checkout of that commit in `-BuildDir` (default
  `C:\build\larp-dilih`, outside the user profile), removed at the end
  (`-KeepBuild` leaves it). The script stops if `larp.exe` or the launcher
  holds a path of this PC's user. The package's own files come from the
  script's checkout, so any commit can be packaged.
- `-Shaders include` (default, the owner's decision of 2026-12-05) packs the
  compiled replacement shaders built from `LARP_SHADERS_DIR`; `exclude`
  leaves `bin\shader-replace` empty (larp stops at its start without the
  folder) and the translator's output runs for those programs.
- `-Runtime` (default `%USERPROFILE%\larp-play\bin`, read only) gives the
  Agility SDK runtime (`D3D12\`, the version `agility.rs` names), `dlss\`
  and `fsr\`; `-VcRedist` the Visual C++ runtime (default: the installed
  Visual Studio's newest x64 redistributable). When either changes version,
  fetch the matching licence into `package\bin\licenses` and update `SOURCES.txt`.
- `SOURCE-OFFER.txt` names no person (the owner's decision): it asks for
  the source in the channel or server the package came from. `-Contact`
  replaces that sentence.

Position fetch stays off and its preview runtime (`D3D12-sm610`,
`shader-replace-610`) is never packaged; neither are game files, saves,
caches or logs. The script checks every file against an allowlist before it
zips.
