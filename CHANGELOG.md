# larp-dilih changelog

## Unreleased

- F10 can offer 5x and 6x frame generation on supported cards. Set `LARP_FG_PRESENT_QUEUE=1`
  before launch to use a separate presentation queue. The new rates are off by default.

## dilih-stable 1.4.1 (2026-12-12)

### Changed

- RT denoiser clarity is Off (the game's own denoisers) by default again; Crisp stays a choice in the launcher and F10
  (`rt_clarity = crisp`, `LARP_RT_CLARITY=crisp`).
- Players coming from 1.4, where Crisp was the default and written into their settings, are moved to Off once at the
  first start of the 1.4.1 launcher; Crisp can be turned back on in the launcher (Settings > Graphics, Picture and
  ray tracing, RT denoiser clarity) or in F10 > Ray tracing, and then stays.
- The dilih console defaults (the launcher's default button) now use Quality upscaling, Low soft shadows, and
  sharpening, Ray Reconstruction and Reflex off (Reflex left at its default, which is off without frame generation and
  on with it). Frame pacing is Off there too.
- Frame pacing defaults to Off: no frame-rate cap and no smoothing, frames show as soon as they're ready. Smooth and
  Cap remain options (launcher, F10 > Display, `frame_pacing`, `LARP_FRAME_PACING=off|smooth|cap`).
- Players coming from 1.4, where Smooth was the default and written into their settings, are moved to Off once at the
  first start of the 1.4.1 launcher; Cap is kept, and Smooth turned back on afterwards stays.
- Soft shadows left at default run at Low, as in 1.3 to 1.4, also without the launcher (`shadow_soft_shadows =
  default`); High or another value you pick is kept. Medium and Ultra are marked "non-console" in F10 and the
  launcher, no longer "known issue".
- Faster shader translation (vodka's fast float lowering, clean-up passes and mesh counts) and VODKA's replacement
  compute shaders are now on by default: `LARP_FAST_FP`, `LARP_VODKA_PASSES`, `LARP_MESH_EXACT` and
  `LARP_VODKA_SHADERS`; `=0` turns each off.
- Four LarpCeption ports are now on by default: the pipeline wait budget kept to the newest frame, leaner
  ray-tracing build bookkeeping, the full barrier after ray-tracing builds, and the render-phase scheduler's dynamic
  pop (with `LARP_SUBRENDER_LPT` on). `LARP_PIPELINE_BUDGET_FIX`, `LARP_RT_LEAN`, `LARP_RT_POST_BUILD_SYNC` and
  `LARP_LPT_DYNAMIC_POP`; `=0` turns each off.
- ATLAS's GPU ports (ciips/ATLAS, ported by WhoTookCiips) are now on by default: parallel ray-tracing structure
  builds, deeper barrier narrowing, narrowed execute-indirect barriers, batched texture submits and the shader D2
  clean-up passes; the loop exit and join edge translation, on AMD cards only before, is now on for every card.
  `LARP_RT_PARALLEL_BUILDS`, `LARP_DEEP_BARRIERS`, `LARP_NARROW_INDIRECT`, `LARP_WDDM_BATCH`, `LARP_SHADER_D2`,
  `LARP_LOOP_EXIT` and `LARP_JOIN_EDGES`; `=0` turns each off. Shaders are translated again once.

### Fixed

- A crash opening the pause menu, Options or F10 with keyboard and mouse: the launcher no longer turns on the menus'
  hover pointer (`LARP_MENU_POINTER=hover` in Further switches still does), and the hover itself now waits while F10
  is open or the game's menu screens are changing, and checks each menu object before asking the game about it.
- Keyboard: Tab and Q switch the wardrobe's tabs (outfits, tops, bottoms...) and other menus' tabs (#378).
- Keyboard: Shift gives a car nitrous for as long as it is held, not only for a moment (#378).
- Keyboard: the arrow keys work in the car minigames (lock-picking, slim-jims, hot-wiring), also with the game's
  single-stick lock-pick (#365, #380).
- A bindings.ini made before 1.4.1 gets these keys once at the next Play; lines you changed yourself are kept.

### New (off by default)

From the ATLAS package (ciips/ATLAS, ported by WhoTookCiips), each behind its own switch; none changes anything
unless set. docs/SWITCHES.md has each.

- Descriptor tables: `LARP_ENTRY_CACHE=1` takes an entry walked from the same record again within a host list.
- Barriers: `LARP_COPY_BATCH_BARRIERS=1` makes back-to-back copies of the layer's share one copy-to-copy barrier.
- Barriers: `LARP_CLAMP_WAIT_NARROW` and `LARP_SYNC_AFTER_COPY` bring two more of 1.2's barrier narrowings to
  1.4.1.
- Recording: `LARP_RECORD_PACK=1` skips setting the same input buffers again and reads kept staged views under a read
  lock.
- Retirement: `LARP_RETIRE_BUCKETS=1` keeps retired objects by submission so each drain takes only the finished ones.
- Draws: `LARP_SKIP_EMPTY_WORK=1` leaves out draws and dispatches with no work before setting their state.
- Root signatures: `LARP_ROOT_SIG_DEDUP=1` shares one root signature object between pipelines of the same bytes.
- Shading rate: `LARP_VRS_CACHE=1` reuses a rate image's downsample on the same list until the image is written.
- Card compare: `LARP_CARD_COMPARE_RUNS=1` compares meeting pieces of one buffer in one dispatch;
  `LARP_SCOPED_DIFFERS_BARRIER=1` narrows the barrier before the in-flight fetch to its flags buffer.
- Counters: `LARP_DRAIN_COUNT`, `LARP_BARRIER_NEED`, `LARP_BARRIER_TAGS` count barriers, waits and state changes, and
  map which pipelines each barrier stands between (from 1.2).
- Bench: `LARP_DRIVE_BENCH=1` flies a fixed route at noon by itself and writes each lap's frames
  (docs/DRIVE-BENCH.md).

## 1.4: shader cache and pipelines, from the 1.3.4 work (Nipeno, unreleased)

### Changed

- Prepare shaders keeps to the game's limit of compile threads for the PC's memory (4 on 16 GB), so it no longer
  risks running a 16 GB PC out of memory; on PCs with many processors and little memory it takes longer.
  `LARP_PRECOMPILE_MEMORY_CAP=0` turns it off.

### New, off by default (to be tested)

- Long drives: a place's pipelines given back when you drove away and needed again on your return no longer pop in
  (the draw waits a moment for its cached pipeline), and are no longer kept for good afterwards; the list of
  always-kept pipelines drops entries unused for 20 runs and 30 days. `LARP_PIPELINES_REASK=1`.
- The first Prepare shaders after a larp update, to be tested: the pipeline lists are kept, and it makes the
  pipelines you played with and the compute ones (what the game waits for at its menu) instead of every pipeline the
  game ever created; the rest follows at the next Prepare shaders. In play larp no longer takes the old version's
  "every pipeline made" for true. `LARP_CACHE_LISTS_ON_UPDATE=trim`.
- The menu's wait on a first start without a cache, to be tested: the longest shader compiles are started first
  instead of in the game's order. `LARP_HOLD_LARGEST_FIRST=1`.
- Long sessions on PCs with a lot of RAM, being tested: a cap on the pipelines kept (`LARP_PIPELINES_CAP=1` for
  20,000, or a number, or `<n>mb`); past it the least recently used ones away from the player are given back, which
  the memory-pressure release never does on such a PC. One asked for again is made again from the cache and can be
  given back again later.

## 1.4 (unreleased)

Everything since 1.3 (1.3.1, 1.3.2, 1.3.3 and the 1.4 work) in one release.

- **Subrender LPT is on by default** (`LARP_SUBRENDER_LPT`; `0` turns it off): the recording threads take the
  heaviest render phases first. A task is kept within 60 numbers of the lowest queued and the row's command-chunk
  reserve is raised, so the reordering cannot stall the threads; below `LARP_SUBRENDER_LPT_MIN_DRAWS` draws a frame
  (6000) the order is left alone. Thanks to cRxw21, whose tests pointed at it.

- **Shader translation changes from sozialamt (PRs #354-#356) are on:** multi-dword scalar and global loads read as one load of up
  to four dwords (`LARP_SMEM_VEC`), fewer group barriers where a console wave runs as two host waves
  (`LARP_EXCHANGE_OPT`), and fewer of those meetings where only one half of a console wave writes LDS
  (`LARP_LDS_ONE_HALF`). `0` turns each off. The first run after updating translates the shaders again.
- **Whole-program optimisation for the release build, plus a build for CPUs with AVX2** (most PCs from 2013 on),
  picked automatically; older CPUs use the standard build (Settings > Advanced > CPU build = Standard forces it, or
  `LARP_CPU_BUILD=standard`). The package has `bin\larp-avx2.exe` beside `bin\larp.exe` (1.4.0 called it
  `larp-v3.exe`; that file is deleted when the new one is there); the launcher's log names the one each Play used.
  The NVIDIA shader heap and Windows' graphics setting (System tab) are set for both programs.
- **larp-dilih is now dilih-stable:** new name for the launcher (`dilih-stable.exe`, was `larp-launcher.exe`), the
  folders and the download (`dilih-stable-1.4.zip`). The launcher's own settings and save backups move from
  `%LOCALAPPDATA%\larp-launcher` to `%LOCALAPPDATA%\dilih-stable\launcher` (copied once at the first start, each file
  checked; the old folder is left as it is). Update to X.Y finds releases under either name.
- **Install folder tidied:** the download holds `dilih-stable.exe`, `README.txt`, `CHANGELOG.md`, `CREDITS.md`,
  `LICENSE`, `guides\` (user guides: getting started, settings, controls, frame generation, performance,
  troubleshooting, where files live; 1.4 adds mods and autosave, and saves: nine), `data\7952987A\settings.ini` (the default settings) and `bin\` (larp.exe and its
  runtime, `bindings.ini`, `BUILD.txt`, `SOURCE-OFFER.txt`, `licenses\`). `HOW-TO-PLAY.txt` moved into the guides;
  CNF's no-launcher scripts (`configure.cmd`, `series-x.cmd`, `series-s.cmd`, `options.ini`, `bin\launch.ps1`,
  `bin\configure.ps1`) are gone. Unzipped over an older version, the program files 1.4 no longer uses are deleted
  (a known list only, each named in the launcher's log; 1.4.0 moved them into `update\old-files-<date>\`, which
  goes too). 1.3's `options.ini` and `controls.ini` are yours and stay where they are.
- **Your saves and cache stay in the install folder** (`data\` and `cache\`, as before), for the launcher and for
  larp.exe started on its own. Earlier 1.4 builds kept them in `%LOCALAPPDATA%\dilih-stable`: if yours are there
  and the install has none of its own, the launcher asks once at the start: **Move here** (instant on the same
  drive; otherwise copied, checked, then deleted there; the free space is checked first) or **Keep using AppData**
  (the Data and Cache folders point at them). Save backups, save sets and the launcher's settings and logs stay in
  `%LOCALAPPDATA%\dilih-stable`. Cache folder, Data folder and `LARP_CACHE_DIR` / `LARP_DATA_DIR` still choose other
  places.
- **VISE on the launcher's Add-ons page, off until you turn it on.** VISE (letilav0's script extender and mod loader,
  MIT) is not in the package: its card's Install downloads the newest release when you press it, checks it against
  the release's checksums and puts it in `bin\vise\`; Update, Verify and Remove as before. The card stays short
  (Install, Load with the game On / Off or `LARP_VISE=1`, Manage VISE). **Manage VISE** opens a VISE page: each
  plugin and script with a line about it and an On / Off switch, done VISE's way (moved into `.disabled\`, never
  deleted), your own files marked, "N of 8 on" for the scripts (VISE's limit), and Open folder. Its plugins start
  off; its keyboard-and-mouse plugin asks first. The autosave script (a save 2 minutes after loading, then every 5)
  comes with dilih-stable in `bin\vise-scripts\` and is installed only with the VISE page's Install autosave.
  Example scripts stay in VISE's in-game menu (F4 > Luau Scripts). Update to X.Y keeps your `vise.ini`, scripts and
  mods; Bring over brings a hand-installed VISE's own scripts, mods and plugins. Without `bin\vise`, or when VISE
  fails to start, the game goes on without it. New guide: `guides\08-mods-and-autosave.txt`.
- **A save manager on the Saves tab:** your slots with the name the game gave each save (the mission, or "(Autosave)
  ..."), date and size, the newest marked (the game's Continue loads it; Play this save says how to load another from
  the game's Load Game, as the launcher never changes a save's contents); Export to a zip, Import a zip or a folder
  (checked first: anything not laid out as the game's saves is refused, #350), Duplicate, Delete (moved into the
  backups) and a note of your own per slot; save sets (named groups of saves in `%LOCALAPPDATA%\dilih-stable\save-sets`,
  switched with a backup first; the set in use shows on the Play tab). Every change backs up all saves first into
  `%LOCALAPPDATA%\dilih-stable\backups`, and Restore a backup lists them. Nothing while the game runs. New guide:
  `guides\09-saves.txt`.
- **Bring over from an older version** now brings your keys (`bin\bindings.ini`) and, from a folder of a version
  before 1.4, its compiled pipelines the cache lacks and its saves when you have none yet.

Launcher
- **A new launcher layout.** Tabs down the left: Play, System, Settings, Add-ons, Saves and Console. Play and Prepare
  shaders are at the bottom of every tab. The window can be resized; on a wide window the page is centred and the help
  is a column beside it. It follows Windows' scaling on each display, Windows' text size and High Contrast, and opens
  at a size that fits the screen.
- **Play** shows the settings that matter most and a line for each thing Play needs (the game, the shaders, the NVIDIA
  shader heap, the System checks, the version), with this PC's graphics card beside Save a bug report. After a run that
  ends in an error it says the error code, what it means and what to try.
- **Clearer advice after a crash:** the Play tab also reads the run's crash report (`crashes.log`) and gives plain
  advice for a graphics card reset (with the NVIDIA shader heap first when it is not set), Windows running out of
  memory or page file, an internal larp error, and a program file that did not load. Show me opens the tab or Settings
  page the advice names; Dismiss hides the note. The advice now names the launcher's real pages.
- **System** checks this PC: the graphics driver, the game's files, the replacement shaders, the NVIDIA shader heap,
  GPU scheduling, which graphics larp runs on, RAM, the page file, free space, overlays and card memory. Each has an OK,
  Warning or Problem tag; a fix says what it changes and asks first, and asks for administrator rights only where
  Windows needs them. Apply all recommended does the Windows ones together.
- **System warns about controller remappers** (DS4Windows, DSX, reWASD, x360ce, InputMapper, JoyToKey, BetterJoy,
  XOutput, AntiMicroX) running beside the game: larp reads controllers itself, so their extra virtual controller can
  make presses count twice or go missing. With Steam running, the line says how to turn Steam Input off if that happens.
- **The Series S console defaults are the console's exactly:** Texture detail stays Full (it was put 1 level down, 2
  on cards under 7 GB). Instead, the System tab's new **Texture detail** line recommends 2 levels down on cards under
  9.5 GB (8 GB and less), the same as the Card memory line's fix; its button opens the setting, and nothing is changed by itself.
- **One rule for defaults: the console's.** The Low end / Medium / High end tiers, the Low-end button and the
  small-card question are gone; a card under 9.5 GB (8 GB and less) gets its lighter settings as a suggestion on System. The
  ray-tracing structures run the console's own too (the dilih button sets Low structures); soft shadows keep larp's Low. A dot marks a setting you changed; Reset tab puts a page back. A setting that
  does nothing with the others as they are is greyed out, and its help says why first. The help is short: what it
  does, the recommended value, a few facts, and More for the rest.
- **Frame pacing is on the Settings tab** (Smooth, the default, or Cap). The frame rate cap is greyed out with Smooth,
  which runs uncapped. RT denoiser clarity is Crisp by default.
- **Updating from 1.3 keeps your settings:** upscaler quality, texture detail and Further switches (Developer mode
  too) carry over as they were. A 30 fps cap becomes 60, once, on the first start of 1.4; the Play tab says so. A new
  install starts with Developer mode off.
- **Controls > Change keys...** changes the keys a situation at a time (on foot, driving, cycling, flying, the
  parachute, menus) and writes them to `bin\bindings.ini` at once, the same file F10's Controls page writes.
- **Screen readers** name every setting's control by its label (with its help's first sentence), read the value a
  painted control shows, and name the tabs, the Settings pages, the text fields, the save list and the key editor's
  keys. Nothing changes on screen.
- **Keyboard shortcuts:** Ctrl+1 to Ctrl+6 show the tabs (Play, System, Settings, Add-ons, Saves, Console), Ctrl+Enter
  is Play (not while typing in a field), and Esc closes the launcher's dialogs, Change keys... too once no key is being
  set. The tabs' and Play's tooltips name them.
- **Save names on the Saves tab no longer show as Chinese characters:** the bytes before the name were read as text;
  now only plausible text is taken, else the slot's number is shown.
- **Saves: Copy from another folder...** copies save slots from an older dilih-stable or larp-dilih folder, a backup
  or a save set: tick the slots, and each goes into a free slot (none of yours is replaced; a backup comes first).
- **Change keys... asks before a key does two things:** a key another action of the same situation already has
  asks first: Swap (the other action gives the key up and takes the keys it replaced), Keep both, or Cancel.
- **Launcher while playing** (Settings > Advanced): the launcher goes to the taskbar once the game's window shows and
  comes back when the game ends (Minimised, the default, as before), or stays as it is (Left open). A maximised
  launcher stays maximised when the game ends.
- **Further switches** shows a line in yellow when it has no `=` or names a switch larp doesn't know (the list comes
  from larp's own code); the line is still given to the game.
- **Themes.** Settings > Advanced has **Theme** (Dark, Light, High contrast, OLED black) and **Accent colour** (orange,
  blue, green, purple, red, pink) for the launcher and larp's in-game panels (the F10 menu, the performance panel, the
  shader progress). A change shows at once, on every tab and pop-up, and the game's F10 menu has the same as Menu
  theme and Menu accent. Dark and orange are the defaults and look exactly as before. High contrast follows Windows'
  High Contrast colours in the launcher when that is on, and is black, white and yellow in the game. Light's in-game
  panels are a light grey, a little more solid, so they stay readable over bright scenes. Text keeps a contrast of at
  least 4.5:1 in every theme.
- **Add-ons:** the MFG Unlocker and VISE each have a card with the version installed, Install or Update, Verify and
  Remove. VISE's on/off switch is on its card.
- **Saves:** your save slots with their date and size, Back up all (into the launcher's backups folder), Restore a
  backup (it asks first and keeps the saves there now as a backup of their own; nothing is deleted), and Copy from
  another folder (slots of an older version, a backup or a save set, into free slots). Settings > Game & Folders >
  Bring over from an older version brings a whole older folder.
- **Console:** larp's newest log in the launcher, with All / Warnings / Errors, a search box and Follow.
- **An update banner at the top of Play** when a newer release is out: "dilih-stable X.Y is available", the version
  installed, the download's size and "Checked against SHA256SUMS before install", with **Update & Restart** and **Later**
  (hidden until the next version). The launcher's first start asks once whether to check for updates at each start (Esc is No);
  with Yes it asks GitHub once a start (one anonymous request), with No it never goes online by itself (Settings >
  Game & Folders > Check for updates at start changes it; `LARP_LAUNCHER_NO_UPDATE_CHECK=1` holds it off and skips the
  question); without a
  banner, a small Check for updates link sits in its place. Update & Restart checks the download against the
  release's SHA256SUMS (and refuses it without one), keeps your settings, saves, shaders, keys and add-ons, and
  restarts the launcher; the program files it replaces are deleted, not kept.
- **The System checks no longer keep you waiting on a busy PC:** every part is read at once, each for at most 8
  seconds, and shown as it comes in; a part Windows does not answer in time says "Couldn't check". launcher.log has
  each part's time.
- **The question about moving your saves and cache** has a Not now button; closing it or Esc is Not now too (it used
  to pick Keep using AppData on Esc).
- **The help card** beside a page lines up with the page's first card.
- **Bring over from an older version:** Esc or closing the first start's question is Not now (it was Don't ask again).
- **Easier with the keyboard and a screen reader:** a setting that does nothing with the others as they are is dimmed
  but can still be reached with Tab and changed, and a screen reader reads why first; the changed dot's tooltip names
  the default (a right click on it puts the setting back); buttons on tabs without the help card have tooltips;
  "Details" and "More" are buttons; Ctrl+Tab and Ctrl+Shift+Tab go through the Settings pages. The window keeps its
  last size and place when it opens on a display with another scaling.
- **VISE:** "Load with the game" is dimmed until VISE is installed; Install autosave offers to turn on vise-luau.asi
  (the plugin that runs scripts), and the VISE page says when the autosave is on but VISE or vise-luau.asi is off.
- **Safer updates and administrator starts:** the update's download and VISE's are capped in size and checked to
  unpack only into their own folder; the replaced files are deleted only after the update finished; the bug report
  also takes out a renamed account's folder name and leaves your save notes out. Before the launcher starts larp.exe
  or larp-avx2.exe as administrator (NVIDIA shader heap, Windows Developer Mode) it checks the file against the
  SHA-256 this release came with, and refuses a file that differs.
- **The first start** looks for the game before asking anything, refuses larp's own programs as the game, and asks
  at most one question. Bring over from an older version brings the compiled pipelines; the translated shaders and
  pipeline lists stay in the old folder. After an update the old version's translated shaders are deleted before the
  first Play, not two minutes into it.
- The launcher's pop-ups are in its own dark style and say what the action does, why, what changes, whether it needs
  administrator rights or a restart, and how to undo it.
- Small fixes: the graphics card is looked up once a session (changing a setting no longer lags); the bug report has
  `precompile.log`; the mouse wheel changes a value only when the control has the focus; a settings file that could
  not be written is reported.
- README names the launcher's tabs and Settings pages as the 1.4 launcher has them (Settings > Graphics, Settings >
  Upscaling & Frame generation, Settings > Game & Folders, Settings > Advanced, the Add-ons tab).

Settings and defaults
- **The package's `settings.ini` no longer holds the ray-tracing structures at Low:** it wrote `bvh_quality = low`,
  which held them at Low on Series X too and showed the launcher's Ray tracing row as Custom; it now says `default`
  (Low on Series S, High on Series X) and the row shows Auto. A console-defaults button still sets its own (dilih:
  Low).
- **RT denoiser clarity is now crisp by default** (F10 > Ray tracing, now shown to everyone; `LARP_RT_CLARITY`): a
  shorter reflection and global illumination history, so light no longer trails behind people and objects for
  seconds indoors, a light two-pass reflection filter, 1.5x reflection range and 1.5x GI cache updates. `off` is the
  game's own. Its values are now written again every frame wherever the game changed them; before, a value the
  game set at world load (0.0) ended `crisp` without a word, so it did nothing in the world (#330).
- **Global illumination Ultra no longer draws an 8 x 8 grid on cars and glass.** Its fixes are on by default and act
  only at Ultra: its reflections take the full-resolution path, the divisions by zero in its reflection settings are
  made finite, and its reflection tiles are no longer freed twice at a frame reset or exit (`LARP_RT_Q3_NAN_GUARD=0`
  turns them off for testing).
- **The 1.2.4 quality defaults are back.** Ray Reconstruction is off by default again (Launcher > Upscaling; a value
  already saved is kept), and the world LOD scale is no longer held (`LARP_LOD_HOLD=1` holds it at the settings
  file's `lod_scale`). DLSS's model is chosen by card: the CNN model (preset E) on RTX 20 and 30, the transformer on
  RTX 40 and 50 (`LARP_DLSS_PRESET` overrides). The ray-tracing structures and the sun and lamp shadows stay Low in a
  player's run; the launcher's Ray tracing row offers Auto, Low and Custom (Ultra, High and Medium in Developer mode),
  and an F10 row with only one choice on your card is not shown.
- **A default `settings.ini` comes in the package** (`data\7952987A\settings.ini`, what a new install starts from): larp's
  defaults, with the ray-tracing structures and lamp shadow maps at the console's own value.
- **Frame pacing: Smooth has no frame-rate cap, Cap has one.** Smooth (the default) lets the game run as fast as it
  can and only holds a frame that comes out clearly quicker than the last few, by a tenth of a frame at most, so it no
  longer dips under a 30 cap and settles within a second after a heavy scene;
  the frame-rate cap applies only with Frame pacing at Cap (a new launcher row; F10 and the launcher grey the cap out
  with Smooth).
- **A smaller log by default (Log: Minimal).** Until the game world runs the log is as full as before (startup, the
  settings and switches, loading); from then on it keeps the fps and present-time lines, the heartbeat, the memory
  watch and every warning and error, about 30 lines a minute instead of about 400, and the counters behind the dropped
  summary lines stop counting. No colour codes in the file. Log: Full (`LARP_LOG=full`, or `info` as before) logs
  everything all along, for testers and bug reports; a saved Log of Full from an older launcher becomes Minimal.
- **The card's clock runs only when something shows it** (the performance panel's GPU % row once F1 has opened it,
  debug logging, `LARP_CARD_TIMES`): one fence signal, a lock and four threads' wake-ups less per submission until
  then. `LARP_CARD_CLOCK=always` runs it from the start, as before.
- More resolutions to pick from (off by default): with `EXTRA_RESOLUTIONS=1` in Further switches, or
  `LARP_EXTRA_RESOLUTIONS=1` set before the launcher starts, the Resolution list (Play and Settings > Graphics) and F10
  also offer 1280x800, 2880x1800, 3200x1800, 3200x2000, 3840x1200 (32:10) and, for three monitors side by side,
  5760x1080 and 7680x1440. Reopen the launcher after changing it. 5120x2880 stays in the list either way. Thanks to
  IBKR-BouncyBot (PR #349).
- **F10: "default" gives larp's default at once** (#330). Choosing default for a row the game had changed (seen
  with the sync interval at 2) kept the game's value until the next start; now it applies larp's own default (sync
  interval 1, soft shadows Low, no frame-rate cap with Smooth pacing) straight away.
- **F10: Reset this page and Reset all pages** at the end of each settings page (#330). Press A twice within 3
  seconds; settings fixed by a `LARP_` switch and the Controls page's keys are left alone.

Controls
- **The launcher's Controls page starts with Play with: Keyboard & Mouse or Controller**, then shows only that mode's
  options. Keyboard & Mouse: the mouse and keyboard rows and the key bindings' buttons (a controller still works when
  you pick it up). Controller: rumble, hold for first person and the DualSense rows; the mouse and keyboard stay out
  of the game. A new install starts on Controller when a controller is connected. Button prompts are in both.
- **Keyboard and mouse replaced: the game now reads the keys itself, as on a PC (native mouse and keyboard, on by
  default).** The keys are in `bin\bindings.ini` (made at the first Play): a controller button's row gives its keys
  everything that button does, an action's row only that action (driving, flying, the bicycle, the parachute, menus).
  New default keys: Space jumps, Shift runs, Ctrl crouches, F melee, E interacts and gets in and out, R reloads, Q
  cover, Tab weapon wheel, M map; W/S drive and the mouse buttons shoot in a vehicle; planes pitch and roll on the
  number pad; the wheel and 1-9 pick weapons. The mouse turns the camera 1:1, points and clicks in the menus and drags
  the map; F2 frees the pointer; Keep the mouse in the window (on) keeps the pointer from leaving it. Change keys on
  the launcher's Controls page (Change keys..., Open bindings.ini, Reset controls, Classic keys for the game's Classic
  scheme) or in F10 > Controls (also the mouse sensitivity, its sensitivity when aimed in and the turn speed cap).
  Button prompts follow the input used last as each menu loads. The 1.3 keymap (`controls.ini`'s situations), its
  F10 Controls page and its launcher rows (Keys reach, Mouse look) are gone; an old `controls.ini`
  is ignored with a line in the log. Controls > Mouse and keyboard = Off gives a plain keyboard stand-in pad instead.
- **Mouse look is 1:1 (raw input, no acceleration, no smoothing, no dead zone).** Always, not a choice: bindings.ini's
  `Acceleration` line is no longer applied (`LARP_MOUSE_ACCEL=1`, a developer switch, brings it back). Look
  sensitivity and Aiming sensitivity are back on the Controls page (1.0 by default, `LARP_MOUSE_LOOK_SCALE`,
  `LARP_MOUSE_AIM_SCALE`): times F10 > Controls' own sensitivities; greyed with Mouse and keyboard off.
- After F10 closes, the game gets its input back as soon as the menu's own keys are let go (a key Windows reports
  held for good or a drifting stick no longer keeps it).
- F10 > Controls: rebinding no longer misses a quick key press. It starts listening as soon as Enter is let go (other
  keys may still be held), and a key tapped between two reads of the keyboard is still caught. Keys still reach the
  game window as before. `LARP_BIND_CAPTURE=old` gives the earlier behaviour.
- Weapon wheel pointer for the mouse (off by default, `LARP_WHEEL_POINTER=1`): when the keys play through the
  stand-in controller (native mouse and keyboard turned off with `LARP_NATIVE_INPUT=0`), the wheel's selection stays
  where the mouse put it instead of jumping back to the middle when the mouse stops. Native mouse and keyboard, the
  default, already works this way. A number instead of 1 sets how far the mouse moves to reach the rim (60 by default).
  Thanks to suren1013 (PR #342) for both ideas.
- Keys held while a menu, the pause screen or the map closes (off by default, `LARP_KEY_QUARANTINE=1`): a key still
  held as the menu closes does nothing in the game until you let it go, so the Esc, Enter or Space that closed it
  doesn't pause again, confirm or jump. Only a menu open for at least 0.15 s counts, and the move keys (and Sprint)
  keep working. Mouse buttons already worked this way.
- The mouse as the right stick on menus (off by default, `LARP_MENU_STICK_MOUSE=1`): hold the `StickMouse` key, or
  Alt when bindings.ini gives Alt nothing else to do, and moving the mouse turns the right stick on a menu screen
  (for example a photo mode's camera angle). The pointer stays where it was, hidden, until you let go. Not on the map
  or F10. Thanks to suren1013 (PR #342) for both ideas.

Game
- **Game language** (Settings > Game & Folders and F10's Display page, `game_language`, `LARP_GAME_LANGUAGE`): the
  game's text and subtitles in English, French, German, Italian, Spanish (Spain or Mexico), Portuguese (Brazil or
  Portugal), Russian, Polish, Korean or Chinese (Simplified or Traditional), whatever Windows is set to. Windows'
  language by default, as before. Taken at the next start.
- **Crowd and traffic density** in F10 > World (25%, 50%, 75%, 100%; `LARP_CROWD_DENSITY`, `LARP_TRAFFIC_DENSITY`).
  At 100%, the default, nothing changes.
- **Cutscenes: people, their shadows and hair no longer go missing for a moment, and shots far from the player get
  their surroundings made ahead.** A list of some 4,300 pipelines (the opening into the first mission, people,
  skinned meshes and hair) is made while the menu is held and kept for the session (`LARP_CUTSCENE_PIPELINES`), and
  the game's camera counts as a second place beside the player while a cinematic runs away from them
  (`LARP_CAMERA_PLACES`), with `cinematic: began` / `ended` lines in the log. `=0` turns each off.

Frame generation and upscaling
- Frame generation offers what the card can do and nothing less: RTX cards keep the generator chosen, the notes say
  what the card gives, and a generator the card cannot run falls back to Automatic's. The generators' names in the
  launcher and F10 changed; `settings.ini` keeps its old values.
- DLSS's kept features are taken again only at their exact render size, so an in-game upscaler mode change no longer
  carries the other mode's preset and history.
- With the Streamline frame generation backend, its out-of-memory warning no longer makes it set its options again
  every frame, and a refused count of generated frames steps down until one is taken (`LARP_FG_RESUME=0` turns both
  off).
- **3x and 4x frame generation on RTX 40 cards now comes with a warning** (#351). Those modes come from the MFG
  Unlocker (or F10's own unlock); NVIDIA doesn't support them on RTX 40 and they can hang the card, whose own maximum
  is 2x. The log, F10 and the launcher's Frame generation row say so. `LARP_FG_UNLOCK_CAP=2` holds RTX 40 to 2x
  (off by default). When the card is removed right after frame generation's waits timed out, the crash line says the
  card stopped responding first.

Smaller cards and memory
- On cards of 12 GB or less the video memory residency priorities are off by default; they cost memory there
  (`LARP_RESIDENCY_PRIORITY=1` turns them on).
- NVIDIA's shader heap is set to 2 GiB from 11 GiB of card memory, so cards sold as 12 GB get it (too small a heap
  is a known cause of device removals and hangs while new areas load).
- AMD cards that ran out of memory at the start (RX 9070 XT) start: larp keeps room below 4 GiB for the game before
  the card's driver loads.
- The views' table: a view written again is looked up once, a free entry is found by bits, and the
  pages of the first 16,384 entries stay while the last 4 pages emptied past them are kept as spares
  (`LARP_VIEWS_TABLE_SPARE`, default 4, and `LARP_VIEWS_TABLE_KEEP`, default 16384; both `=0` as in 1.3).
- Pipeline workers are held to the PC's installed memory (4 on 16 GB, 6 on 24, 12 on 32, 16 on 64, 24 above).

Frame preparation (on by default)
- Upload buffers are kept and reused (`LARP_UPLOAD_POOL`), screen-tile programs run only the parts the screen needs
  (`LARP_INDIRECT_SPLIT`), buffer-ahead notes are taken under a read lock (`LARP_COPYAHEAD_RW`), and streamed
  textures are made where their read lands (`LARP_TEX_AHEAD`). `=0` turns each off.
- The present's own list is sent the short way (`LARP_PRESENT_FAST`).

Fixes
- **Frame generation comes back after the map, menus and loading screens (DLSS, Skodar and FSR frame generation)**
  (#320, #337). DLSS frame generation checks the card's video memory when it is switched back on after the map or a
  menu, and on a full card it stayed off; Skodar never checked whether it came back, and FSR's could stay off after a
  failed start. Now, when the game's world returns without generated frames, the generator is switched off and on
  again (or its context made again), giving back unused video memory first where the card is short, and again at
  longer waits while it stays off. The log says `<generator> frame generation: resumed after N s` when it comes back.
  `LARP_FG_RESUME=0` turns this off.
- **Crash reports now capture the graphics card's crash data on the next crash** (the one-time capture used to be
  spent on a start that didn't crash). After a crash without it, DRED stays on until a crash is captured, for at most
  5 starts (`LARP_D3D12_DRED`).
- **Audio: `LARP_AUDIO_REVERB=0` no longer silences some dialogue** (#346). It muted every reverb effect of the
  game, but the game sends some voices (phone, radio, distant ones) only through a short one. Now only the long reverb
  tails go silent; the short filters and those that carry mostly direct sound keep playing. The log's audio minute line
  counts both.
- **Audio on 5.1 and 7.1 speakers** (#352): the log has an `audio: spatial setup` line at the start (the device's
  channels and speaker mask, what Windows' spatial sound offers and the stereo fallback's state). The game mixes
  stereo on surround speakers while Windows' Spatial sound is off; until that's fixed, the README says to turn on
  Dolby Atmos for Home Theater or DTS:X for Home Theater.
- **Saves: a folder put into the saves folder by hand is no longer deleted at the start** (#350). larp took any
  folder there without `~` in its name for its own old save layout, copied only the files at its top and removed the
  rest, so a save slot or version copied in the wrong place lost its contents. Now only a folder with exactly the old
  layout is converted, the copy is checked first, and the old folder is kept, renamed `<name>.migrated-<date>-<time>`.
  Any other folder is left as it is, with a line in the log. `LARP_SAVE_MIGRATE=0` turns the conversion off.
- **Saves are easier to look into.** The log names the save slots found at the start and the folders not read as a
  save, with why (names only). The bug report has a `saves-tree.txt`: the file and folder names under the saves
  folder, no contents. The launcher's Data folder picker refuses the game's own data folder (`7952987A`), a saves
  folder or a folder inside one, and says why: with a saves folder there the game looked one level too deep and
  started a new game (#350).
- **Hard square shadow blocks on sunlit faces.** Fused multiply-adds in translated shaders are now a multiply and an
  add, not DXIL `FMad`: on NVIDIA a tiled shadow program rebuilt a surface's normal wrong under `FMad`, and sunlit
  faces and skin shadowed themselves in 16 x 16 squares and an X-shaped cross (`LARP_FMA_SPLIT`, on by default; `=0`
  gives the old form; from the bandaid larp fork). Part of the shader cache key: changing it recompiles every shader.
- **The graphics driver's background shader compiling, on PCs without Windows Developer Mode.** larp switches it off
  at the start, but Windows only allows that with Developer Mode on; without it the driver kept re-compiling shaders
  in the background for minutes. Now the log warns about it, the launcher's
  System page has a Windows Developer Mode check with a **Turn on (admin)** fix (Windows Settings > System > For developers turns it off
  again), and until then those threads run at idle priority (`LARP_D3D_BG_IDLE`, `=0` turns it off). (found by
  cRxw21)
- AMD cards (RDNA 2, 3 and 4) under Windows: a fix for the device loss (0x887A0006) a few minutes into the world
  (#345, RX 9070 XT). Pixel shaders read a descriptor's place in the heap from one lane, as the console does, so the
  driver's compiler cannot make an address outside the heap of it (`LARP_HEAP_FIRST_LANE`, on by default on AMD cards
  under Windows; `=0` turns it off). Found and fixed by simo292a.
- DRED (device-removed data) turns itself on for the start after a removal again; the precompile before Play took
  the mark first.
- The launcher's logs (`precompile.log` and each `larp-*.log`) show `<user>` in place of your Windows user name, as
  the bug report does.
- The shader cache's folder follows the card's real IDs, so a frame generation unlocker no longer makes every shader
  compile again.
- Ray tracing: its counts buffer is in card memory.
- **Audio clicks and pops (from larpcity/larp).** A loud voice moving on to its next stretch of sound no longer clicks
  at the join (the overlap carried across was cut at full scale). The end of a phone or radio voice no longer gets a
  short burst of made-up sound, and its last part is no longer lost. Damaged sound data is read more safely.
- **Ray-traced lamp shadows (Medium and up) without black squares and mosaic in interiors**, without the flickering
  static at night and with soft edges no longer too light (`LARP_LAMP_SHADOW_FIX`). From zeldapkmn/larp-RT.
- **Ray-traced sun shadows through trees and other see-through surfaces follow their texture**, so leaves keep their
  shadow detail; road markings and tire marks no longer shadow the road under them, while fences and gratings still
  cast shadows (`LARP_SUN_LEAF_ALPHA`). From zeldapkmn/larp-RT.
- **Global illumination Ultra's reflections without the dark hatched pattern, the multicoloured vertical lines and
  the ghosting** (`LARP_GI_ULTRA_REFLECT_FIX`). From zeldapkmn/larp-RT.
  These three are on by default; `=0` turns each off.
- Fixes with no switch: a read lock's close no longer leaves a write lock open at the same address (a write's last
  upload was missed); an async call's completion routine is taken before its status is published; a queued
  DirectStorage read holds its file until it has run; the raw view shifts' table owns its buffer; a released
  buffer's copy is let go after the buffer table's lock; a pipeline stream's shader bytecode is read unaligned.

For testing (off by default; docs/SWITCHES.md has each)
- **The mouse turns a minigame's right stick without Alt** (`LARP_NATIVE_MINIGAME_POINTING=1`, #314): while the game
  has turned the camera off and given the right stick to a minigame (a safe's dial), the mouse points the stick.
- **Warm manifest** (`LARP_WARM_MANIFEST=1`, or `=verify` to check it): a start passes over the pipelines it would
  make only for their blob when a file beside the blobs names a blob already on disk, without translating or
  describing them.
- **Pipeline progress panel can be hidden** (Settings > Advanced > Pipeline progress, `LARP_HIDE_PIPELINE_BANNER=1`):
  the panel across the top while pipelines are made is left out; the pipelines and the menu's wait are as before.
- Small cards: `LARP_VRAM_BUDGET_MB`, `LARP_HEAPS_FREE_RANGES`, `LARP_HEAPS_BUDGET`, `LARP_SMALL_CARD_TRIM`,
  `LARP_KEPT_AGAIN`, `LARP_SPIKE_GIVE_BACK`, `LARP_RT_REHYDRATE_SLIM`, `LARP_SMALL_CARD_PROMPT` (the launcher's
  small-card question), `LARP_DLSS_VRAM_RESERVE_MB`.
- Stability tests: `LARP_FG_COPIES_FREE_ONLY`, `LARP_RT_UPDATE_CHECK`, `LARP_RT_UPDATE_NO_SIZE`, `LARP_VIEW_SLACK`,
  `LARP_MERGE_RETRY`, `LARP_HEAP_PASS_STAMP_AFTER`, `LARP_REPLACE_FALLBACK`, `LARP_CONSOLE_INSN_EXPIRE`.
- CPU: `LARP_MIPS_SEND_FAST`, `LARP_MIP_TRIM_FRAME`, `LARP_TEX_EARLY=guarded`, `LARP_FENCE_WAITONADDRESS`,
  `LARP_LOCK_TRIMS`, `LARP_MENU_HOLD_CAP`, `LARP_PIPELINE_WAIT_BOOST`, `LARP_DRIVERCACHE_INDEX`,
  `LARP_CARD_DIRTY_LOCKFREE`, `LARP_DESC_SWEEP_OUTSIDE`, `LARP_MIP_RETIRE_ONCE`, `LARP_REFLEX_FG_NOSLEEP`,
  `LARP_MENU_PREMAKE`, `LARP_DRIVER_CACHE_AT_MENU`, `LARP_GEOMETRY_CHUNK_MB=1` (default 4), `LARP_PREP_AT_CLOSE`
  (each list's constants, upload blocks and rectangle vertices copied on its own thread as it closes).
- PCs without GPU upload heaps (Windows 11 22H2 and 23H2): `LARP_CVV_FALLBACK`, `LARP_STAGE_WINDOWS`;
  `LARP_CARD_MAP=off` simulates such a PC.
- More `rt_clarity` presets: `max` (for fast cards: one reflection
  filter pass, 3x reflection range, the shortest global illumination history, nine times the GI cache updates,
  softer lamp shadow blends), `raw` (the reflection denoiser off into Ray Reconstruction; only while Ray
  Reconstruction runs, crisp otherwise; `rr_passthrough` still works and no longer needs Developer mode) and `auto`
  (raw while Ray Reconstruction runs, else crisp).
- `rt_clarity = gi` (F10 or `LARP_RT_CLARITY=gi`): only the global illumination part of `crisp` (shorter GI history,
  1.5x GI cache updates), the reflections left as the game has them, to tell GI history apart from the reflection
  changes.
- `LARP_GI_BATCH=16` or `24` (or `<iterations>x<batch>`): more global illumination cache samples per update at the
  same history length (the game's rate is 1x8).
- `LARP_RR_RT_BLEND=<cap>`: caps the reflection history at global illumination Ultra for Ray Reconstruction (`0.75`
  about four frames, `0` one frame with the reflection blur skipped).
- The log lists what each global illumination tier sets (`rt tiers:` lines: the four rows at the start, and the
  probe spacing, history and cache update rate in effect at each tier change).
- Benches: `LARP_LIVE_TIME_RESET=1` sets the game's clock back to the session's start time at every live arm flip
  (`LARP_LIVE_FILE`), so the lighting does not drift between arms.
- Audio (from larpcity/larp): `LARP_AUDIO_LOCK` (the game's sound buffers kept in memory, against crackle that grows
  over a long session), `LARP_DSP_AVX2` (the reverb's sums with AVX2 instructions, on processors that have them).
- Measuring: `LARP_WAIT_PROFILE=1` (the game's waits by place, every 5 s), `LARP_PREP_TIMES=1` (each submission's
  preparing by stage and step, every 30 s).
- `LARP_JOIN_WAKE=1` and `=all` are refused with a warning: they crashed the game during world load. `report` still
  counts. (found by cRxw21)
- Shader translation (sozialamt, PR #353): `LARP_F16_HOST_ROUND` (16-bit float narrowing by the card's own
  conversion; exact only where its proof test passes on the card, and it needs native 16-bit shader operations).
- **From Nipeno's launcher 1.3.4 (thanks, Nipeno):** after an update or a Bring over, the first Prepare that Play
  starts makes the pipelines you used and every compute pipeline first (`--used-only`), and the next Play's makes the
  rest; Bring over brings the older folder's whole cache (translated shaders, compiled pipelines, the pipeline lists,
  `dstorage\`, `images\`) where your cache lacks it, nothing of yours replaced; the window opens where and as big as
  you left it (while that is still on a connected display); `--print-env` no longer writes settings.ini; F10 texts:
  the frame generation description names the RTX 40 row as a row, and stale "since 1.x" notes are gone.
- **The launcher no longer goes online by itself:** the update check at every start is off until you say Yes to the
  first start's question (a new row, Settings > Game & Folders > Check for updates at start, changes it); Check for updates on the Play tab asks when
  pressed. It is the only such button (Settings > Game & Folders no longer has a second one).
- **Console defaults, five buttons:** the first start (for a player with no settings from before) and Settings >
  Graphics > Console defaults... offer **Series S**, **Series X**, **dilih** (the settings dilih-stable is tested and
  tuned with on our PCs, with Low ray-tracing structures), **PlayStation 5** and **PS5 Pro** (from a datamine of the
  console versions' settings: PS5 as Series X; PS5 Pro with global illumination High, ray-tracing structures Ultra and
  distant-light shadows on, while sun and lamp shadows and soft shadows stay Low). **dilih** is the default, picked
  first; the window also names the console that matches the card (Series S on a laptop GPU or a card under 9.5 GB). Each sets the console, texture detail, ray tracing and the
  picture keys that go with them; everything else stays. The launcher's Ray tracing row offers Ultra, High and Medium
  to players again and tags High and Low with their console. (ported from Nipeno's launcher 1.3.4 PR)
- **Ray-tracing structures at the console's own detail:** `bvh_quality` is no longer held at Low for players; left
  at default it runs the console's own (High on Series X, Low on Series S), and F10 and settings.ini take its whole
  list. Sun and lamp shadows stay
  held at Low and soft shadows keep larp's Low default. F10 tags the structures' values by console ("low (Series S)",
  "high (Series X)") and marks known issues as "known issue" without an issue number (the description still names
  it). (ported from Nipeno's launcher 1.3.4 PR)
- The first start after updating translates the game's shaders afresh once: one file of the
  shader translator (`emit/lanes.rs`) was not part of what the shader cache checks, so a change there could have kept
  older translations, also in a cache brought over from an older version. A test now fails when a translator file is
  missing from the key. (ported from Nipeno's launcher 1.3.4 PR)

## 1.3 (unreleased)
- **Card memory near its budget (cards with 8-12 GB):** larp gives its empty geometry and ray-tracing memory blocks back when the card is near its budget (90%) and no longer makes new ones ahead there; new pieces go into the fullest blocks so that blocks empty out and can go. A block a draw needs is still made, and the log says so at most once a minute. `LARP_HEAPS_GIVE_BACK=0` turns it off.
- **Long sessions: pipelines unused for a long time are released when the PC runs short of memory, so private memory
  stops climbing on 32 GB PCs.** Short of memory means the commit at 85% of its limit or the game's private memory at
  70% of the PC's RAM (from the memory watch's look each minute); then, every 30 s, up to 256 pipelines unused for 5
  minutes, not in the general set and with no place within 150 m (250 m in a vehicle) are given back, oldest first.
  One asked for again is made again from its cache within the frame instead of its draw being skipped. The log says
  each release and the first re-asks ("asked again after release"); the memory watch's summary has "pipelines
  released N, asked again M". `LARP_PIPELINES_RELEASE=0` turns it off, `=always` releases whether or not memory is
  short (for testing).
- **Long sessions: larp's table of the game's resource views now forgets what the game has let go, so its memory no
  longer only grows (and no longer doubles into one big block).** The table is kept in pages of 4,096 views instead
  of one block that doubled (in 1.2 it reached 2.2 GB in one piece); a page whose views are all gone is given back;
  a view whose resource the game released is forgotten by its counter resource too; and views without a resource,
  which only pile up once the shapes of placed views run out after hours, are capped at 1,048,576 and the oldest
  that nothing used since its last look are let go (one asked for again is made again, never read stale). The
  memory line (`LARP_MEMORY_LINE=1`) now gives the views alive, entries free, MB held, entries removed, views aged
  out and pages given back, and the MB of placed views' shapes. `LARP_VIEWS_TABLE_TRIM=0` turns it off.
- **Autosave every 5 minutes, as a VISE script** (`bin\vise\scripts\autosave.luau`): with VISE installed and on
  (launcher: VISE mods On, then the VISE button), the game saves every 5 minutes of real time, the first save 2
  minutes after loading; when the game refuses (a menu, a mission moment) or a save is running it tries again 20 s
  later. Delete the file to turn it off.
- **Rebind keys in the game: F10 → Controls (#213).** Pick a situation (On foot, Driving, Weapon wheel, ...), then
  an action: A (Enter) listens for a key that replaces its keys, Right for one added to them; Shift, Ctrl or Alt held
  with a key or mouse button makes a combination (Shift+E, Ctrl+Mouse4), and the mouse buttons and wheel can be bound.
  Esc cancels, Delete clears, Y sets the action back to the shipped keys; each situation's last row resets it, and
  "Reset all to default" every situation. A key another action of the same situation already has is said ("E is
  also bound to Interact"), to keep on both, swap or cancel. The change works at once on the keyboard's stand-in
  pad, prompts that load from then on show the new key, and controls.ini is written in place: only that line of
  that section changes, comments, order and unknown lines stay (saved through a `.new` file, then renamed). With
  Keys reach = The game (native keyboard and mouse) the game's own table is made once at the start, so the actions
  it takes (marked RESTART) get their new key at the next start. After DelusionalWizard/Delusion (DelusionFix
  v1.7.2, 5651802, GPL-3.0-or-later), itself from gamingwithhomie/larp and Darner (TrustNo1, GPL-3.0).
- **Very fast mouse flicks keep up (keyboard and mouse).** A fast swipe no longer loses part of its turn or snaps
  back: the mouse's counts gathered while a frame or streaming hitch held the camera up are kept 350 ms instead of
  100, and while the camera blends between the third- and first-person view both views turn by the same counts in the
  same game tick (before: only within 1.5 ms, so a slow frame turned one and not the other and the character
  flicked). The menus and the weapon wheel are read once a poll (every 8 ms) instead of at every raw mouse packet
  (1000-8000 a second): less work on the game window's thread. `LARP_MOUSE_THREAD=1` (off by default, for testing)
  reads the mouse on a thread of its own at high priority instead of on the game window; it is then the only raw
  mouse reader, so the mouse is not lost after Alt+Tab or menus (#243). Adapted from LarpCeption d2f1ae8
  (larpalpatin, GPL-3.0-or-later), by way of DelusionalWizard/Delusion d81f6c1 (GPL-3.0-or-later).
- **The camera in charge is read (game build 1.0.2.1).** larp now knows whether the game shows its normal camera,
  the cinematic camera in a vehicle, or another one (cut-scenes, scripted cameras), as a signal for the controls.
  Nothing changes with it yet: in the cinematic camera the [vehicle] keys already press its prompts (auto drive:
  refuel's Q, and melee's X on the default scheme; speed: S and W). `LARP_CAMERA_DIRECTOR_LOG=1` logs each change;
  `LARP_CAMERA_DIRECTOR=0` turns the read off. After DelusionalWizard/Delusion (DelusionFix v1.7.2, 5651802,
  GPL-3.0-or-later).
- **Ray-tracing and shadow settings are no longer locked: each defaults to the console's own (Series S or Series X; soft
  shadows and ray-tracing detail Low on both), any value can be picked, and picking a value the consoles don't use asks
  first, naming its known issue (such as #244).**
- **Held keys keep what they press when the situation changes: the weapon wheel stays open (#280) (RC5).** A key
  held down keeps the bindings it pressed until it is let go, as long as their section is still in play: the
  weapon wheel's key stays the wheel's once the wheel ([tab_menu]) opens, even where [tab_menu] gives that key to
  something else (a tester's Q, `weapon_menu = Q | long` with `switch_tab = Q`, closed the wheel). New presses
  take the new situation's keys as before; a key held out of a car or across a menu opening or closing takes the
  new situation's binding at once (W walks, it does not go on pressing the throttle). Holding the minigame key
  (U) no longer switches [minigame] on and straight off again. At the start larp also adds the wheel's keys to
  [tab_menu]'s `keep_open` where a controls.ini lacks them (an older file, or a remapped wheel key) and says so
  in the log ("controls: weapon wheel keys kept open in tab_menu (Q)"); with Keys reach = The game that keeps the
  remapped key on the wheel's keep-open button too.
- **Diagonals on keys are no stronger than a straight push (RC5).** W+D (and I+L, the minigames' look keys) push
  the stick to the edge of its circle, not 1.41 of it: no faster walking or turning on a diagonal; on
  controls.ini and bindings.ini. The idea after DelusionalWizard/Delusion (GPL-3.0-or-later).
- **Bikes lean on Shift and Ctrl; Q and Ctrl no longer fire or drop the gear on bicycles and planes (RC5, owner).**
  On a motorbike ([vehicle]) and a bicycle Shift leans forward (stoppie) and Ctrl back (wheelie). They took
  keys there: the handbrake is Space alone (Shift no longer), duck moves from Ctrl to Z, a bicycle's sprint from
  Shift to V. In [aircraft] Q no longer fires (RB) and Ctrl no longer works the landing gear (G does); on a bicycle
  Q no longer fires and Ctrl no longer rings the bell (H does). A new line, `none = keys`, makes keys press
  nothing in a section (the keymap's `[aircraft] none = Q, Ctrl` and `[bicycle] none = Q`). The parachute keeps F
  to detach and E to brake (its section works once a parachute is told apart; it is not yet).
- **More default keys (RC5; after Delusion's hardwired ones, bindable here):** P pauses (with Esc), CapsLock is
  focus (with T), Mouse4 opens the weapon wheel and holds it open (with Tab), Mouse5 takes cover (with Q). Each
  is free in every section; the launcher brings an older controls.ini's unchanged lines up to them. The keymap's
  header now says that larp takes F1, F2, F7, F9 and F10 first.
- **Alt+Enter and Alt+Tab are Windows' (RC5).** With Alt held the mouse is the right stick, but not after Tab or
  Enter came with Alt (until Alt is let go), so neither moves the camera; and Alt+Enter no longer presses
  `pad_a` (Enter: A, a jump), nor Alt+Tab the wheel. A file's own `Alt+Enter` binding still works.
- **Keys reach = The game: a pad button keeps working where an action's keys went (RC5).** As with R2 in RC4,
  native input put an action's keys (the weapon wheel's, a jump's) into the game's pad button entries as their
  second source, which can stop such an entry hearing the pad's own button; the second source now carries the
  pad's button (the stand-in pad's too) as well. `LARP_NATIVE_PAD_BUTTONS=0` turns it off.
- **Upscaler auto exposure is a setting now (RC4.1).** The upscaler (DLSS, Ray Reconstruction, FSR) can measure the
  picture's brightness itself instead of using the game's exposure: Off (the default since 1.3) keeps the game's
  exposure and no brightness pumping at night; On is the old way. Launcher → Upscaling, F10 → Upscaling, or
  settings.ini `upscaler_auto_exposure = off|on`; taken at the next start. `LARP_UPSCALER_AUTO_EXPOSURE` still wins.
- **Exit Game in the pause menu is on by default (RC4.1).** Pause → Game → Exit closes the game to the desktop.
  F10 → Display `exit_game = off` (or `LARP_EXIT_GAME=0`) turns it off; game build 1.0.2.1 only, as before.
- **1.3 pre: the shader/pipeline compile time estimate is steadier and closer.** The Preparing shaders window's
  "about N min left" is now the whole job's (the translations' phase counts the pipelines to come), each kind of
  item has its own measured cost (a compute pipeline compiled, a graphics one compiled, one loaded from or passed
  over for its cached blob, a translation) on a moving average of the last seconds, and cached items count as near
  free. This PC's costs and how far a cancelled run got are kept in the cache (`pipelines\precompile-times.txt`),
  so the next estimate starts from them at once. The launcher shows it rounded (under a minute, minutes, about
  N h M min), counts down between updates and follows a new estimate over some seconds instead of jumping; it never
  says 0 while work remains. Before a first measurement it says "working out the time left" for ~10 s.
- **1.3: The launcher shows only settings you can change; Developer mode shows all.** A row held to one value in a
  player's run (today Screen gradient, held On; Ray tracing is a player's to pick since the console defaults) is not
  shown, and a row with some values held back lists only the others; with Developer mode on (Advanced, or `DEV=1`)
  every row and value shows, as before, and turning it on or off shows or hides them at once. "Locked" follows the
  game's own rule: the launcher tests check that larp-game settings.rs holds no settings.ini value back in a
  player's run, so every row that writes settings.ini is shown with all its values. Nothing says what is left out.
- **1.3: Launcher defaults now match the game: VISE mods off by default; vignette on; hidden menu off; render
  scale at the game's default.** The game's hidden menus are off by default: they show the game's own graphics and
  dev settings, not needed for a normal playthrough (`LARP_GRAPHICS_MENU=1`, or the Game's hidden menus row set On,
  places them). The camera button cycles third-person views only (Close, Medium, Far, on foot and
  in vehicles); first person is F7, or holding View on a controller (launcher option). `LARP_VIEW_FIRST_PERSON=1`
  puts First Person back in the cycle; the hidden menus never add it.
  VISE starts only when its row is on (`LARP_VISE=1`; the VISE button turns it on), and the vignette is on as the
  game ships it (Vignette: Off is still `LARP_NO_VIGNETTE=1`). Render scale (upscaler off) stays at Default, the
  game's own two thirds (its retail image's temporal scene scale, which larp checks byte for byte before its native
  display mode for other sizes such as 21:9 or 16:10 raises it to the full size). The VISE button now lines up with
  the rows above it, and the Render scale (upscaler off) label no longer runs under its list (at 100, 125 and 150 %
  scaling). Settings chosen before stay as chosen.
- **1.3 pre: a Developer mode box in the launcher (Advanced).** On gives the game `LARP_DEV=1` (kept as `DEV=1` in
  Further switches, so typing it there ticks the box and unticking takes it out): every locked setting is unlocked,
  for testing only. Turning it on asks first (OK/Cancel, Cancel by default), a red DEVELOPER MODE shows above Play
  while it is on, and the run's log and the bug report's system.txt say so. Off by default.
- **1.3 pre: the launcher sets NVIDIA's shader heap before Play.** At the driver's default 512 MB the game is
  reported to crash with device removed (0x887A0005), and larp's own try at each start cannot write the setting
  without administrator rights. On NVIDIA cards Play now runs `larp nvprofile` first (one quick line) and, where it
  needs the rights, asks once ("Set it now? Windows will ask for administrator rights once"). After a No it does
  not ask again; Advanced > **Set NVIDIA shader heap (admin)** sets it any time. A failure never holds Play back.
- **The NVIDIA shader heap is only marked done when it is set (#294).** A No, a cancelled Windows prompt or a
  failure is kept as not set, with larp's code: Play does not ask again, but "NVIDIA shader heap not set" shows
  above Play until the Advanced button sets it. Each run's log and the bug report's system.txt say the state.
  configure.cmd sets it too (Enter keeps the game folder it has), and the game's warning names the launcher's
  button, configure.cmd and `larp nvprofile` as administrator.
- **A controller's R2 shoots again with Keys reach = The game (native keyboard and mouse) (RC4 hotfix; owner
  report, DualShock 4).** Native input gave the game's shoot entry on R2 the left mouse button as its second source,
  and that entry then no longer heard the pad's trigger (L2 aimed, R2 did nothing). The second source now carries
  the pad's trigger as well, so R2 and the left mouse button both shoot. `LARP_NATIVE_PAD_TRIGGERS=0` turns it off;
  `LARP_INPUT_LOG=1` logs the triggers each second (pad, keyboard/mouse, the game's pad, what native input fed).
- **First person switched off with F7 no longer comes back at the game's camera switch (1.3).** After F7 on and off,
  the first press of the game's View button (M, or View on a pad) within 10 s now goes to the game's next
  third-person view, never first person; while F7's first person is on, the View button no longer runs the game's
  own first-person toggle; and switching off from the game's own first person now gives the third person the View
  button cycles (it gave a mode the button did not cycle). `LARP_FIRST_PERSON_LOG=1` logs every change of the game's
  view mode and the fields around it, for reports.
- **First person from the controller: hold the camera button (option, off by default).** Launcher > Controls (or
  F10 > Controller, at once): with *Hold for 1st person* on, holding the pad's camera button (View on Xbox, Create or
  the touchpad press on PlayStation) for half a second switches first person on and off as F7 does, and the game gets
  no camera step from that hold: the controller's way into first person. Its taps still cycle the third-person
  views, given to the game as the button comes up. In menus, the map and pause the button works as before, and the keyboard
  is not affected. Works with every controller larp reads (XInput, DualShock 4, DualSense) and either Keys reach.
  `pad_first_person_hold = on` in settings.ini, or `LARP_PAD_FIRST_PERSON_HOLD=1`.
- **Sun shadows are now held at Low: hair casts its shadow again (higher levels left hair out of the sun's
  shadows) (RC4; in 1.3 replaced by the console defaults: Low stays the default, other values can be picked after a
  warning).** Every settings tier, launcher preset and F10 gives Low, and other values are hidden; `DEV=1`
  (Launcher → Advanced → Further switches) still offers them, for testing. The blocky tiles Low once showed are gone
  since the shadow fixes; say if you see blocky sun shadows.
- **People flashing into a T-pose for one frame (NPCs, the player while switching weapons): likely fixed (RC4).**
  A buffer the game set up early in a frame was read a frame late; larp now readies it in time. Say if you still
  see it. `LARP_VIEW_PASS_CATCHUP=0` turns the fix off for testing.
- **The new Atlas memory and GPU-time work is on by default (RC4):** now on are the texture budget v2 (streamed
  textures leave by where their objects are on the map, large mip levels before small ones;
  `LARP_MIDLAYER_BUDGET=atlas`), the kept textures using the card's spare room (`LARP_MIDLAYER_CAP`), the driver's
  shader cache trimmed only at quiet times (`LARP_DRIVER_CACHE_QUIET`), the game's barriers between compute passes
  waiting for less (`LARP_COMPUTE_CHAIN_TEX`, `LARP_SYNC_AFTER_COMPUTE`) and the ray-tracing builds' barriers waiting
  for less (`LARP_RT_ENHANCED_BARRIERS`). `=0` turns each off (`LARP_MIDLAYER_BUDGET=0` is the old oldest-first
  order). `LARP_COMPUTE_CHAIN=1` alone and `LARP_BARRIER_COALESCE=1` stay off test switches. README: Atlas package
  ports.
- **Also on by default (RC4): the graphics heap and buffer objects written straight into card memory, and the
  driver's background shader work off.** `LARP_HEAP_DIRECT` and `LARP_OBJECT_DIRECT` (PR #289; PCs without GPU
  upload heaps keep the copy queue) are on, `=0` turns each off; the D3D12 runtime's background shader recompiles
  are off, `LARP_D3D12_BACKGROUND=1` brings them back. With everything on, the owner's A/B: 1 % lows 24.3 -> 33.3
  fps, long frames 4.6 -> 0 a minute, same average fps, clean picture.
- **Blue outline along water edges with DLSS fixed without flicker (RC4).** DLSS now gets the mask the game makes to
  tell its upscaler where water and other moving surfaces are, so their history no longer builds up into a blue edge
  along railings, poles and shores. The once-a-second history reset that hid it made the whole world flicker and is
  off now (`UPSCALER_RESET_MS=1000` brings it back); `WATER_MASK=0` turns the mask off. Say how your water looks.
- **AMD: no more GPU crash (device removed) when drawing some weapons** (#286; larpcity's NO_LIVE_QUADS AMD
  default). On AMD cards under Windows, shaders that cut out pixels are now prepared the way larpcity's AMD builds
  prepare them, which stops the crash (seen when taking an M16 or Duke 5.56 out of a car trunk). NVIDIA and
  Intel cards are unchanged. `LARP_NO_LIVE_QUADS=0` turns it off.
- **Button prompts follow the device you use:** keyboard keys with mouse and keyboard, pad buttons with a controller
  (PlayStation symbols for a DualSense or DualShock 4, Xbox buttons for other pads). They switch as soon as you press
  something or move the mouse or a stick properly; a resting mouse or a drifting stick does not flip them. This is the
  new Auto (the default); Xbox, PlayStation and Keyboard keys still fix them (F10 or the launcher's Button prompts).
- **A controller's right stick turns the camera again while you also use the mouse** (1.3 playtest RC3 report). The
  mouse and keys now add to the pad's sticks instead of taking their place, so a small mouse movement no longer stops
  the right stick. With native keyboard and mouse the right stick also works without a weapon wheel key.
- **New default keyboard layout (owner's):** melee on X, look with I J K L, phone and menu navigation on the arrow keys,
  map on M, tab switching on E, holster unbound, and the mouse moves the camera in minigames. A new install gets it;
  the launcher's Reset to default gives it to an existing controls.ini.
- Melee is X everywhere (on foot, in vehicles, on bicycles, swimming); the 'Left click on foot' option is gone: the left mouse button shoots.
- **Enter makes a new line in the launcher's Further switches box** instead of starting the game (#283).
- **No more 20 fps lock on slower PCs, and full frame rate on the zoomed-out map.** Smooth frame pacing held every
  frame to the slowest tenth of recent frames (at most 50 ms), so uneven frames pinned some PCs at exactly 20 fps;
  it now holds frames at most a fifth over the typical frame. (Frame pacing: cap was the workaround.)
- **HDR tone mappers work on more setups (#257).** Where the game draws its HDR output with a rebuilt copy of the
  program, the tone mapper's replacement now loads for it too (`HDR_PQ_REBUILD=0` turns that off).
- **No more dimming and brightening at night.** The upscaler (DLSS, Ray Reconstruction, FSR) no longer runs its own
  auto exposure; it uses the game's exposure. `UPSCALER_AUTO_EXPOSURE=1` in Further switches brings the old way back.
- **Test switch, off by default: `LARP_EXPOSURE_READ_SYNC`** for the picture dimming and brightening over and over at
  night. The game sets its brightness from a light measurement it reads back a frame later; larp handed it whichever
  measurement had arrived, sometimes the newest and sometimes an older one. `=1` always gives the newest (waiting up to
  4 ms for it), `=hold` keeps the last value until the newest arrives. `LARP_EXPOSURE_READ_LOG=1` only counts what the
  game got, in a line every 5 s.
- **Test switch, off by default: `LARP_TILED_GUARD=whole`** for sun, lamp and hair shadows (brunofgmag, larpcity
  PR #432, its final form). Nine tiled shadow shaders keep a safety check our form leaves out (on another build,
  leaving it out froze an RTX 4080), and shaders short of registers are prepared a little differently. All shaders
  are prepared again once when it changes: say whether the shadows look the same and the game runs as fast.
- **Test switch, off by default: `LARP_HEAP_DIRECT=1`** (Nipeno, PR #289): on PCs with GPU upload heaps (Windows 11
  24H2 or later with Resizable BAR on; 22H2 and 23H2 have none), the game's graphics heap is written straight into
  card memory the CPU can reach, instead of going through the copy queue that every GPU submission waits for. On the
  PR's PC it was about 1 ms a frame faster (36.1 -> 35.0 ms), the slowest 5 % of frames 42.7 -> 40.4 ms, and the
  GPU's wait for the copy queue 3.6 -> 1.4 ms. Unset, nothing changes; PCs without GPU upload heaps use the copy
  queue whatever it says. `LARP_OBJECT_DIRECT=1` (also off) writes the game's buffer objects in place too (in the PR
  the slowest frames were about 2.5 ms faster, the average was not). Watch for flicker or wrong pictures.
- **`LARP_UPSCALER=0` leaves the game's own upscaler, as `off` does** (it showed off in the settings but still
  hooked the upscaler). The on-demand capture's length is now `LARP_CAPTURE_RUN` (it shared `LARP_CAPTURE_FRAMES`
  with the list of frames). Developer tools, all off: `LARP_CARD_SPLIT=<hashes>` times a named pipeline's draws on
  their own, `LARP_CARD_TIMES` also times the game's copies, barriers and clears and a list close's work,
  `LARP_CPU_SAMPLE_START=<file>` starts the CPU sampler when the file appears, and input scripts can time a step
  with `warm+<seconds>s` from the end of "Loading cached pipelines" (Nipeno, PR #289).
- **Test switches, off by default: PR #282's ray-tracing tuning (Ultra RT 2.0, sov87),** in place of PR #248's
  first form. `gi_high_plus = on` no longer raises High's roughness cutoff, which drew bright 16 x 16 squares on
  glossy car paint. `rt_clarity = crisp` is now meant for DLSS and Ray Reconstruction alike (a light reflection
  filter, 1.5x reflection range, GI probe updates 1x12 instead of 2x16) and leaves lamp shadows alone;
  `rr_passthrough` no longer spends 9x the GI rays and is on the breaking list (its raw noise grains and smears
  under Ray Reconstruction): it runs only with `LARP_DEV=1`. Both modes are put back each frame where the game's
  time-of-day and weather put their own values back. For global illumination Ultra (developer runs only):
  `LARP_RT_Q3_NAN_GUARD=1` now also guards Ultra's roughness vectors, switches its reflections to the game's
  full-resolution path (no 8 x 8 dot grid), splits eight of its indirect dispatches, and stops a double free of
  its reflection tiles; `LARP_GI_ULTRA_PROBES=32|16|8` sets Ultra's GI probe spacing apart from its reflections.
  Every value is checked against the game's own before it is written.
- **No more getting stuck in first person.** When the game came up in first person on its own (for example from a
  session that saved in it), switching first person off (F7 or F10) had no third-person view to go back to; it now
  gives third person back once, at the switch.
- **Shorter logs with ray reconstruction's reflections:** the "hit distance texture found" line is said once per texture size and format, not up to 90 times a second.
- **The view pass's line is off by default:** `LARP_VIEW_PASS_AHEAD=1` adds its line every few seconds; the pass itself stays on (`=0` turns it off).
- **No slowdown in the start after a GPU crash:** crash data now marks the card's command trail only where the shader program changes, not at every draw; crash reports still name the last programs.
- **Clearer log when an indirect draw is dropped:** the line says why (for example its pipeline still compiling) and is said once per reason.
- **Faster file paths and steadier video memory by default:** `LARP_FILES_FAST_DRIVES` and `LARP_RESIDENCY_PRIORITY` are on (`=0` turns either off).
- **Shorter first-start "Compiling pipelines" wait** (sozialamt, PR #261). The pipelines are compiled largest
  first, so no long compile is left for the end, and while the game waits at its menu for them it uses one compile
  thread per logical processor of your CPU (16 instead of 12 on an 8-core, 16-thread CPU); once you are in the game
  it goes back to the old count, so play keeps its CPU headroom. A test switch, off by default:
  `LARP_DEFER_UNUSED_COMPUTE=1` stops holding the menu for the compute pipelines no earlier session used and makes
  them in the background instead.
- **Test switches for less CPU work, all off:** `LARP_PAGE_SENDS=1` (a buffer the game rewrites sends only the
  pages that changed), `LARP_CELL_CACHE=1` (the recording threads look up their texture records without queuing on
  one lock), `LARP_LAZY_TOUCH=1` (less bookkeeping per GPU submission), `LARP_PLAY_COMPILERS=2` (two pipeline
  compile threads once you are in the world), `LARP_OVERLAY_THREAD=1` (the performance and progress panels are
  drawn on a thread of their own) and `LARP_REGION_KEEP=1` (fewer memory queries for one emulated instruction on
  Intel and older AMD CPUs).
- **New, off for testing: a community performance contribution (by sozialamt).** Faster shader clean-up, fewer
  ray-tracing barriers, a lighter submit path, copies recorded on several threads and quicker first starts, each
  behind its own switch (README, "PR #272 ports"), plus a paired A/B bench (`scripts/bench-ab.ps1`). On now: fixes for
  game paths on network and `\\?\` drives, and for descriptor heaps that are destroyed and made again.
- **Smooth frame pacing is on by default.** The game's frames are held to the time they have lately taken, so they
  come at one even rate (and frame generation's pictures with them) instead of quick-slow-quick. `frame_pacing = cap`
  (F10 → Display → Frame pacing, or `LARP_FRAME_PACING=cap`) goes back to the cap alone.
- **F10 shows only the settings you can change there.** Settings held to one value, settings fixed for the run by
  a launch variable or the launcher's Further switches, and the experimental ones (the game's untested fields and
  rows marked "(untested)") are hidden, and still apply as set; a page left empty (Ray tracing) is skipped. A page
  with hidden rows says so at its foot; `DEV=1` in Further switches shows everything.
- **For testing only: `LARP_DEV=1` unlocks every setting.** Put `DEV=1` in Launcher → Advanced → Further switches and
  the F10 menu offers every value of every setting (lamp, sun and soft shadows and global illumination from Low to
  Ultra), settings.ini takes them, and the switches known to break the game take effect. The log says so at the start
  and names each value it let through, and F10's header says "dev mode: settings unlocked". Not for normal play: the
  values it unlocks are the ones that broke the picture for players.
- **Lamp shadows are Low until the Medium black-block bug is fixed.** From Medium up, players saw black
  stair-stepped 16 x 16 blocks where street lamps and other lamps cast shadows (on the ground under people, for one);
  at Low they are gone. So Low is the default and the only choice: settings.ini, F10, the game's menu and every
  launcher ray-tracing preset keep ray-traced lamp (local) shadows at Low (the game's own default). The cost: at Low, hair has no shadow of its own, so hair lit from behind looks a
  little brighter. The sun's shadows still go up to Ultra. For testing, `DEV=1` (Launcher → Advanced → Further
  switches) lets lamp shadows go up to Medium, High or Ultra again.
- **New: pick Low end, Medium or High end the first time the launcher opens.** The one that suits your graphics card
  is already picked (8 GB cards and laptops: Low end; 10 to 12 GB: Medium; 16 GB and more: High end). A tier sets
  texture detail, the upscaler and its quality, ray tracing and frame generation, and nothing else; every one can
  still be changed afterwards. If you have played before, your settings stay as they are and nothing is asked. The
  Picture page's Settings tier button changes the tier at any time.
- **Fix: no crash when a setting makes the game rebuild its frame (switching the upscaler in F10, for one) with
  `rt_clarity` or `gi_high_plus` on.** larp's hook on the game's reflection reset cut an instruction in half, so the
  game lost a saved value and crashed (a call of address 0) at the first frame rebuild after loading. larp now
  refuses any hook that would cut an instruction, instead of placing it.
- **On by default: `LARP_SUBMIT_AHEAD`** (`=0` turns it off) prepares the game's GPU submissions on a thread of larp's
  own, in the game's order, so the game's submit thread no longer spends about 8-9 ms a frame inside them;
  `LARP_SUBMIT_AHEAD_MERGE=1` also sends back-to-back submissions to one queue as one. With `LARP_CARD_TIMES=1` a
  new line every 5 s says how long the card stood idle between lists and why.
- **Fix: the HDR tone mapper chosen in the launcher or F10 now turns on at the next start.** `hdr_tonemap` (and its
  peak and grading) in settings.ini is now read before the replacement shaders are, as `LARP_HDR_TONEMAP` already
  was; it still needs HDR on, and the variable still wins over the file (issue #257).
- **The HDR tone mapper is in the launcher (Display, under HDR), and F10 says when it waits for a restart.** Its
  shaders are read once, at the start: turned on in F10 when it was off, it is marked RESTART and its peak and grading
  rows say "restart to apply" until the next start (before, they looked active and did nothing). With HDR off those
  rows say "needs HDR on", and a tone mapper can still be chosen for a start with HDR on. Switching between tone
  mappers, or to off, in a run that started with one still works at once.
- **No stutter from the controller features with no PlayStation pad connected.** The pad reader, the Bluetooth
  haptics and the USB haptics each looked for devices every 2 to 3 seconds on their own clocks (the haptics also
  listed every audio device), which cost long frames with nothing connected. Now they share one device list,
  Windows tells larp when a device is plugged in or out, and with nothing changing they look only every 30 s; the
  audio devices are listed only while a DualSense is on USB, and the game's sound mixer does no haptics work
  until a DualSense plays them. The features stay on by default.
- **Fix: a lowered streaming budget no longer leaves the map on its loading screen.** With `--stream-budget` or
  `LARP_STREAM_AUTO=1` (smaller cards), the game's small streaming categories (16 MB or less) keep their own budget
  instead of being cut with the pool's; the large ones are still lowered as before. Nothing changes where the budget
  is not lowered.
- **Two new test switches, off by default:** `LARP_TEX_EARLY=1` makes streamed textures on one thread of their own
  ahead of the frame that uploads them (at most 256 textures and 64 MB waiting), so the frame's recording does not
  make them itself; `LARP_ANISO_16=1` filters every anisotropic sampler at 16x for sharper roads and ground seen at
  a slant (pipelines that use one are compiled once more on the first run with it on).
- **Two more test switches for HDR and frame generation, off by default:** `LARP_HDR_PQ_REBUILD=1` is for HDR
  with a tone mapper chosen that still looks like the game's own HDR: the game may draw its final HDR step with a
  rebuilt copy of the shader larp replaces there, so the game's own highlight roll-off ran after the chosen tone
  mapper. The switch replaces that copy too, so the roll-off is skipped as intended. `LARP_FG_HUDLESS=auto` keeps
  the HUD out of generated frames with every frame generator except FSR's, where that is left off (one crash was
  reported with it under FSR on another build; with the switch set, the HUD may smear a little in FSR's generated
  frames). With `LARP_RR_FIXES=reset` the log now also says when Ray Reconstruction is tried again after a failure.
- **Test switch, off by default: `LARP_TEX_AHEAD=1`** makes each streamed texture on the storage thread that read
  it, before its upload is queued, instead of during the frame that uploads it. Standing still, the slowest 1% of
  frames rose from about 26 to 29 fps at the same average speed; it is held back while water reports from the first
  1.3 playtest build are looked into.
- **Keyboard and mouse now work on the game's default control scheme.** Up to 1.2.4.2 the keys pressed a pad laid
  out for the game's Classic scheme, so on the default scheme Shift jumped, Space punched and Ctrl ran. Now the
  same keys do the same things on the default scheme: Shift runs, Space jumps, Ctrl and C crouch, Ctrl and Z held
  rest, V melee, R reload, and in a car V melee, on a bicycle Space bunnyhops. The simple controller layout
  (`bin\bindings.ini`) is laid out for the default scheme too (Space A, Ctrl B, R X, Shift sprints, H the left
  stick), and the key prompts show the keys that press each button. If you set the game to Classic for 1.2, set it
  back to its default, or put `control_scheme = classic` under `[mouse]` in controls.ini (`LARP_CONTROL_SCHEME`)
  for the old buttons.
- **The shader cache no longer grows forever.** Every larp update that changes the shader translator (1.3 makes
  all ~5,400 shaders again), every combination of Further switches you try and every graphics driver update
  wrote a whole new set of shaders or pipelines into `cache\`, and nothing ever deleted the old ones. Now each
  translator and switch combination keeps its shaders in a folder of its own (`cache\shaders\<key>`), and at
  every start of the game, a few minutes in on a background thread at the lowest priority (never in the way of
  the menu or the game), larp deletes everything this build cannot use: shader sets of other versions and
  switch combinations, the shaders of 1.2 and older, pipeline folders of other drivers, pipelines no run has
  read for two months, and the leftovers of a crash. Over the size cap (`LARP_CACHE_MAX_GB`, 24 GB by default,
  `0` no cap) the pipelines read least recently go too (none read in the last week; the shaders in use never).
  The log says what was freed in one line.
  `LARP_CACHE_PRUNE=0` turns it off, `LARP_CACHE_PRUNE=dry` only says what it would delete. Only larp's own
  folders inside the cache folder are ever deleted: never the game's files, your saves or settings. The
  launcher's Folders page shows the cache's size and has a **Clean old cache** button (same rules, also
  `larp clean-cache [--dry]`).
- **Native with the game's own anti-aliasing, and frame generation and sharpening with Upscaler off.** Upscaler off
  is the game's own anti-aliasing (TAA) at the new **Render scale (upscaler off)** row (F10 and the launcher's
  Upscaling page, settings `scaling_mode`, `LARP_TAA_SCALE`): 100% is native, the output's size with the game's TAA
  and no upscaling; the default stays the game's two thirds. Before, the game's own always rendered at two thirds
  (the old "Render scale (title's)" row wrote a setting the game does not size by). Frame generation (DLSS on RTX
  40/50 or with the MFG Unlocker, FSR elsewhere) and Upscaler sharpening now work with Upscaler off too: they take
  the game's TAA pass's depth, motion vectors and picture, as they take DLSS's or FSR's otherwise. To play it:
  Upscaler Off, Render scale (upscaler off) 100% (native), Frame generation 2x or more, Sharpening as liked. F10 no
  longer greys out frame generation, its generator and sharpening with the upscaler off; the launcher no longer
  turns frame generation off with it. Defaults are unchanged (DLSS with Ray Reconstruction on RTX, FSR elsewhere).
- **Faster: three speed changes on by default after testing** (about +7% fps on our pan test, 34.9 to 37.4 at
  matched scene detail, with no extra stutter): fewer clock reads and copies outside the lock in the game's buffer
  feed (`LARP_TRIM`, `LARP_HEAPFEED_UNLOCKED`), mesh pipelines compiled on a worker before first use
  (`LARP_MESH_WARM`), and the once-a-frame buffer-view pass made ahead of the frame (`LARP_VIEW_PASS_AHEAD`). Each
  `=0` turns it off.
- **DLSS with Ray Reconstruction is the default upscaler on RTX cards** (new installs and Reset): cleaner
  reflections, shadows and bounce light for about 2 ms a frame. Settings you already chose are kept; the
  launcher's Ray Reconstruction row turns it off.
- **Keyboard and mouse: one merged default keymap, and an optional simple controller layout.** controls.ini stays
  the default and now also has the simple layout's keys where they are free: F (Y), Q (RB), Ctrl (L3), V (View)
  and the arrow keys (D-pad) everywhere, and Shift as the handbrake. A controls.ini of 1.2 gets them too; its map
  and handbrake lines, if still as 1.2 had them, are brought up once at the first Play or when brought over from
  an older version (the old file kept as controls.ini.before-1.3; `LARP_KEYMAP_TOPUP=0` turns that off). The
  simple controller layout (`bin\bindings.ini`: the same keys in every situation, and I, K, J, L turn the camera
  so keys alone can play) is a choice: Folders > Mouse and keys > Change... > Simple controller layout. The
  launcher's and F10's mouse sensitivity rows work with either. Controllers work as before.
- **Controller features on by default.** Haptics on a DualSense by USB (`ds_haptics`; off: launcher Haptics Off,
  F10 DualSense page or `LARP_DS_HAPTICS=0`; a launcher that wrote the old default, off, gets on once, and an off
  chosen after that stays), Haptics over Bluetooth (test) (`ds_bt_haptics`; off: F10 DualSense page or
  `LARP_DS_BT_HAPTICS=0`), a DualSense or DualShock 4 on larp's own HID reader with SDL3.dll there (`LARP_DS_HID`;
  `LARP_DS_HID=0` gives it back to SDL) and the mouse look's cursor clip set only when Windows does not hold it
  (`LARP_CLIP_ONCE`; `LARP_CLIP_ONCE=0` sets it at every poll as before). Without a PlayStation pad the pad parts stay idle.
- **DualSense haptics over Bluetooth, a test (`ds_bt_haptics`, on by default, see above; `LARP_DS_BT_HAPTICS`, F10 DualSense page row
  "Haptics over Bluetooth (test)").** With Haptics on, a DualSense on Bluetooth gets the game's haptic effects as a
  PS5 sends them: the haptic sound, after the volume, boost, softening, strength and comfort rows, at 3000 Hz in the
  pad's own report 0x32, 93.75 a second, from a thread of its own that drops a report rather than wait. The motors,
  triggers and light bar keep their own report. Over USB nothing changes. The format is egormanga's SAxense research
  (see CREDITS), written anew here.
- **A DualSense or DualShock 4 on larp's own reader with SDL3.dll there (`LARP_DS_HID`, on by default, see above).** SDL keeps
  every other pad and leaves these alone; larp's reader drives them with its own output report (the motors at their
  full range, the trigger effects, the light bar), as when SDL3.dll is missing. Compare the rumble and the trigger
  effects with and without it.
- **DualSense output report (larp's own reader):** the motors' rumble emulation and haptics select are sent only
  while a motor runs, as SDL does, so the haptics are not muted while the motors are still; the first player's
  light comes on with the light bar.
- **Rumble boost (`ds_rumble_boost`, F10 DualSense page; `LARP_DS_RUMBLE_BOOST`):** 150%, 200% or 300% of the game's
  rumble on a PlayStation pad's two motors, each at most its full speed (a player's report). 100%, the game's, by
  default.
- **The trigger rumble reaches a DualSense's triggers.** The game holds a resistance on a trigger most of the time (a
  gun's on R2, a light hold on both in a vehicle), and that held effect hid the trigger rumble (gunfire, the engine,
  the road) on the same trigger, so the triggers never buzzed. Now the rumble buzzes over it and the resistance comes
  back when it stops; the game's own trigger vibration still wins. `ds_trigger_buzz = off` keeps the old feel.
- **Crash fixes, on by default:** the crash after about half an hour of play with "index out of bounds" while a
  descriptor table was built (the list kept from the frame before was short of an entry; it is now built whole and
  the log says so once); a fence the game releases while a queue still waits on it or will signal it is kept until
  the queue is done with it; a rectangle draw whose vertex range runs past 4 billion is refused instead of reading a
  tiny span; a sampler record left in a slot of the game's view heap becomes an empty view there; and barrier sync
  scopes the D3D12 rules do not allow are widened to the full scope. No picture change.
- **Three switches to A/B test, off by default** (README "larpcity/larp v1.3.0 ports"):
  `LARP_DSTORAGE_READERS=1` (each loading worker reads through a file handle of its own on an SSD: faster archive
  reads), `LARP_UNSPILL_FALLBACK=1` (shader translation: programs short of registers keep their lane spills moved
  one by one rather than not at all; shaders are translated again once) and `LARP_RT_INDEX_ALL_BLOCKS=1` (ray
  tracing: very large meshes' index buffers are copied whole).
- **More speed switches to A/B (all off by default; each read once at start):**
  `LARP_SUBRENDER_LPT=1|<n>|all` (the recording threads start a batch's heaviest render phases that wait on nothing
  first; with the recording threads above five), `LARP_LIGHTING_BOOST=1` (the lighting phase, the longest, at
  time-critical priority), `LARP_JOIN_WAKE=1|all|report` (the main thread's task-graph joins wake job workers for
  work queued in their pools; `report` only counts), `LARP_WRITEBACK_SKIP=1` (the title's cache write-back loop over
  the fed heap's ranges is not run after they are announced), `LARP_HEAPFEED_WAIT=block` (with
  `LARP_HEAPFEED_UNLOCKED=1`: a send waiting for the fed heap's bytes sleeps until they are taken instead of
  yielding in a loop), `LARP_VIEW_PASS_PRIORITY=above` (the view pass thread of `LARP_VIEW_PASS_AHEAD=1` above
  normal priority), `LARP_CORES=spread` (console processors on different host cores before any core's second
  hardware thread) and `LARP_BCPACK_BC7=fast` (streamed BC7 textures unpacked with BMI2; the same bytes). Every game
  address patched is checked against the game's own bytes first, and nothing is placed when one differs.
- **Cheaper heap pass and texture placement, to A/B (off by default):** `LARP_FAST_HEAP_PASS=1` (the once-a-frame pass
  over the heap's buffer views finds the views a change names by an index of their ranges, keeps its list of copies
  as views come and go, and asks a list's refreshes under one lock instead of some 6,000), `LARP_HEAP_HELD_SNAP=1`
  (with it: the copies the pass only holds go to a list as one shared set, rebuilt only where it changed) and
  `LARP_TEXHEAP_FAST=1|cache|late` (the card's sizes of a texture description kept per thread; the budget asked only
  when the texture heaps there are have no room).
- **Fixes to try (off by default):** `LARP_SRV_EXACT_OFFSET=1` (a typed buffer view not on an element of its copy is
  made at its exact byte offset, on cards with byte-offset views, instead of left empty), `LARP_PLACE_ATOMIC=1` (the
  check of copies placed in the card's memory against four fifths of its budget and its count in one step),
  `LARP_SHADER_FLAGS_EXACT=1` (a shader's ordered-views and wave flags match what its code uses after the clean-up;
  translates the shaders again) and `LARP_RT_NULL_GUARD=1` (ray-tracing structure reads refuse addresses under 64 KiB).
- **Atlas mid-layer for streamed textures (off by default, being tested):** `LARP_TEX_LINKS=1` lists every streamed
  texture the game is handed (its file and index, shape, finest level, where the player stood) in `tex-links.tsv`
  beside the pipeline blobs, and changes nothing. `LARP_MIDLAYER_BUDGET` chooses which kept mip texture leaves the
  card first, learning each texture's places in `tex-places.tsv`: `hybrid` keeps oldest first but spares, among the
  oldest few, textures used near the player or where a vehicle is heading; `1` orders the whole list by place (far
  first, near last); `age` keeps oldest first and only counts, as the baseline. Every mode logs re-reads per 1,000
  drops the same way, for the A/B. `LARP_MIDLAYER_KEEP=<MB>` tries a larger kept store. `LARP_VRAM_LINE=1` writes
  the layer's card memory line every 30 s in a release build too. With all of them unset nothing changes. README
  "Atlas mid-layer".
- New A/B switches against crackle when many sounds play at once, all off by default: `LARP_APU_WORKERS=1` (Opus
  decoding and conversion on threads of ours instead of the game's audio thread), `LARP_DSP_THREAD=1` (the reverb's
  convolutions on a thread of ours), `LARP_XMA_POOL=1` (XMA voices' buffers kept and reused, no allocation on the
  audio threads) and `LARP_XMA_RESCAN=1` (a voice started during a decoding pass is served in that pass). The sound
  is the same; what changes is which thread does the work and when. See the README's audio section.
- **Ultrawide: with the radar at the screen's edge the crosshair now stays centred.** The radar took along every
  HUD draw submitted after it until the next masked group, and the crosshair is one of them; now only a draw whose
  own transform puts it in the radar's corner (the clock and mouse glyph beside it) moves. `LARP_HUD_GROUP=old` is
  the old rule, for comparison; `LARP_HUD_LOG=1` logs each draw of the radar's group and whether it moves
  (`hud group:`).
- New A/B switch, off by default: `LARP_WATCH_INDEX=1` makes the once-a-frame pass over the view heap's buffer views
  find the views whose memory changed by looking the changes up in an ordered index of the watched ranges, instead of
  asking each of some 70,000 ranges about every change (about 4 ms of processor time a frame on the pass's thread in
  the measurement it came with). The same views are brought up to date; nothing on the card changes.
  `LARP_FAST_HEAP_PASS=1` has an index of its own for the same lookup and takes precedence when both are set.
- **Measuring tools for testers and developers, all off by default:** `LARP_GPU_PROF=1` ranks where the graphics
  card's time goes, by pipeline and kind, every ten seconds; `LARP_RT_TOP_BATCH=1`, `LARP_RT_REFIT=1` and
  `LARP_RT_FAST_TRACE=3` or `4` try cheaper ways of building the ray-tracing structures (with a line of build
  counts in the log); `LARP_SETTINGS_SCRIPT=<file>` changes settings at set times during a run without writing
  settings.ini, to compare them on the same route; `LARP_CARD_MAP=off` runs as a PC without Resizable BAR would.
- **Launcher: Skodar is switched to Automatic on cards other than RTX 40/50** even with the MFG Unlocker on (it
  does not reach Skodar), and its note says so, instead of the game quietly falling back to FSR (#247).
- **Skodar frame generation no longer gets stuck at 2x after the card runs short of video memory (#297).**
  Streamline's out-of-video-memory warning no longer counts as a failure, a count sent short is raised again once
  Streamline can say its most, and the log says when Streamline reports the card out of video memory. The start
  no longer says Skodar is held to 2x before Streamline has said what the card can do.
- **Hitch log rate-limited:** at most 5 hitch lines a second as before; the others of that second are counted and
  said in one line when it ends (`hitch: ... and 37 more over 50 ms in the last 1 s, longest 412 ms`, with `folded`
  and `longest_ms`).
- **Quad mask variants by target set (`LARP_QUAD_WARM=targets`, off; A/B):** the start also makes ahead the quad mask
  variant of every listed graphics pipeline drawing to the target set of one a draw asked a variant of, instead of
  compiling it at its first draw in play. Some 13,000 more variants, so off by default. The pipelines-queued log line
  says `quad_rule` and `quad_target_sets` (patch for larp-dilih 1.2.1 shared by the owner, author unknown).
- **Rain clouds now bring rain (#249).** The rainy weather types the weather cycle uses (rain, showers, drizzle,
  thunderstorms, tropical storms) pointed at precipitation settings with no rain in them, so the sky clouded over
  and nothing fell. Each now takes the game's own rainy setting of its kind, found in the running game's memory
  (nothing on disk changes) and put back after every save load; how often and how long it rains stays the game's.
  The log says how many were fixed (`weather: rain fix:`). On by default; `LARP_RAIN_FIX=0` turns it off. After
  KetcappDev's Universal Rain Fix.
- **Global illumination is held at High at most.** Its Ultra made the reflections full resolution, which drew an
  8 x 8 black/purple grid on cars and glass at 1440p and up and divided by zero in the reflections' constants (PR
  #248). A settings.ini or old F10 choice of Ultra now gives High, with a line in the log; a developer's run
  (`LARP_DEV=1`) keeps the game's own.
- **PR #248's ray-tracing options, for testing (all off by default, none in the launcher):** `bvh_quality = ultra+`
  (the game's tier 4 ray-tracing structures; settings.ini or F10), `gi_high_plus = on` (GI High with three of
  Ultra's upgrades; `LARP_GI_HIGH_PLUS=1`), `rt_clarity = crisp | rr_passthrough` (the reflection, GI and lamp
  shadow denoisers tuned live; `LARP_RT_CLARITY`), `LARP_RT_Q3_NAN_GUARD=1` (Ultra's degenerate reflection
  vectors made finite), and `LARP_RR_FIXES=reset,fallback,exposure` (three DLSS Ray Reconstruction fixes). Every
  game address is checked against the game's own value before anything is written, and a group that differs is
  left alone with a warning. A larger ray-tracing positions pool is `LARP_RT_POSITIONS_MB=2048`; the log now warns
  once when the pool is full.
- **Save a bug report (launcher):** one button makes a zip on the Desktop with the newest log (and the one before
  it from the last 24 hours), the game's settings.ini and crashes.log, controls.ini, the bindings file, launcher.ini,
  BUILD.txt and a system.txt (Windows, processor, RAM, card and driver, displays and refresh, versions), and shows
  it in Explorer. No saves, cache or game files, nothing over 50 MB, the Windows user name in paths replaced by
  `<user>`; nothing is uploaded.
- **Logs say more:** a `heartbeat:` line every 5 minutes (average fps, 1% low, frames over 50 ms and the longest,
  card memory and private bytes, the settings fingerprint); the shader cache's counts at world entry and every 10
  minutes; the window minimized, restored, resized or moved to another monitor, and Windows changing the display's
  mode (size, refresh, HDR); the game menu's own setting changes; the card's memory budget moving 5% or more; the
  default sound output device (and its loss); controllers' USB or Bluetooth link, and XInput pads unplugged.
- Logs set to 'Warnings only' keep the once-a-minute/5-minute performance summaries (fps, 1% low, long frames,
  memory), and the first one comes after 1 minute, so every bug report shows how the game ran.
- **Picture fixes in the replacement shaders:** no more light or dark 16 x 16 squares in sun and ray-traced
  shadows (also after a restart), fewer shadow speckles, no black or flashing road decals in shade, and steadier
  bounce light indoors.
- **Vignette Off works again without HDR:** the main composite pass had a replacement shader that still drew the
  vignette (Vignette Off only edited translated shaders, and a replacement takes the translation's place). A
  Vignette Off version of that replacement is used now; HDR's replacement already had its own vignette strength.
- **Reverb can no longer silence the game's audio:** an impulse response with NaN or infinity is refused, a bad
  input sample counts as silence, and a block whose output goes non-finite or far past full scale is muted and
  the reverb starts again (before, one NaN could stay in the mix and the sound went quiet).
- **No more hitches when DLSS Ray Reconstruction blips to Super Resolution and back (#214).** On single frames
  (the first seconds in the world, after cut-scenes) the game also binds a smaller set of render targets shaped like
  its G-buffer; taken as the guides, it put Ray Reconstruction off for that frame, and the DLSS feature was made
  twice (Super Resolution, then Ray Reconstruction again): a 300 to 570 ms frame and a soft picture each time.
  Now the G-buffer that covers the scene is used (`LARP_RR_GBUFFER_BY_SIZE=0` goes back); up to 30 frames in a
  row without guides run on the running feature with the last guides (`LARP_RR_HOLD=0` turns it off), and only a
  longer gap (a menu, a load) switches, with a warning in the log; a feature a context replaced is kept and taken
  again on the way back, one at most, none on cards under 10 GB (`LARP_DLSS_KEEP=0` turns it off).
- **Movie skipping is gone from player builds (green TV screens):** the launcher's Movies row is removed, and
  `LARP_SKIP_BINK` / `LARP_SKIP_INTRO` (Further switches, an old saved launcher choice) only act in a developer's
  run (`LARP_DEV=1`). The launcher's Intro row (straight to the menu) stays.
- **The interface is sharp again at 1440p.** The game draws its interface (HUD, menus, map, text) at 4K, and
  at any output other than 4K that picture was shrunk onto the screen by sampling it only once per pixel. At 1440p
  (1.5 texels per pixel) that weighted the texels unevenly, so thin strokes faded and smeared. Now each pixel
  averages the whole patch it covers. 1080p (exactly 2:1) and 4K look the same as before. On by default;
  `LARP_PLANE_FILTER=0` goes back. The log has a `present sizes:` line each time the sizes change: the game's
  picture, its interface plane, the window and the DLSS render size.
- **Keyboard and mouse no longer stop working after a while** (#243). The mouse was let go whenever the game's
  window lost the focus for a moment (Alt+Tab, an overlay, a pop-up) or a controller was touched, and only a left
  click in the window took it back; until then the mouse did nothing and the keys fell back to a fixed table, so
  WASD still moved but E, F, Space, Shift and the mouse buttons did nothing. Now the mouse is taken back as soon as
  it moves in the window again (not after F10 or F2, which give the cursor back on purpose), the keys keep
  `controls.ini`'s binds while the mouse is let go, moving the mouse a little way hands control back from a
  controller as a key or a click already did, and the mouse's raw input is registered again whenever the window
  gets the focus back. With native keyboard and mouse (`LARP_NATIVE_INPUT=1`) the mouse as the right stick
  (`mouse_mode = stick`, Alt held) and look keys now reach the camera too. On by default; `LARP_KBM_STAYS=0`
  goes back to 1.2.4.2's behaviour. The log now has a line when the focus, the mouse capture or the device in use
  (keyboard or controller) changes, and a WARN when keys or mouse buttons are held for 5 s in the focused window
  but the game gets nothing, or the mouse moves over the window but no raw mouse input arrives.
- **DLSS on RTX 20 and 30 cards uses NVIDIA's CNN model (preset E) by default**, in place of the transformer models
  (M, and K for DLAA), which have no fast paths on those cards: NVIDIA's own figures give an RTX 3060 about 1 ms
  for DLSS at 1440p (performance mode) in place of about 5 ms. RTX 40 and 50 cards keep the transformer.
  `LARP_DLSS_PRESET` (`DLSS_PRESET` in the launcher's Further switches) still picks any preset; the log says which
  preset was taken and why.
- **Textures no longer flicker for a frame or two as finer levels stream in.** A finer level is shown only once the
  card has copied its bytes; before, views could show it while the copy was still queued. On by default;
  `LARP_LEVELS_AFTER_COPY=0` turns it off.
- **Test switch, off by default: `LARP_SKIP_WATER_RESOLVE=1`** skips the water reflections' temporal resolve
  (`9a33a94e28209a2f`) against bright blue streaks along the shore lines. It was on in the first 1.3 playtest build
  and is held back while water reports from that build are looked into.
- New A/B switch, off by default: `LARP_DSTORAGE_PRIORITY=normal` runs the DirectStorage workers at normal priority
  instead of below the game's threads, which may bring distant textures in sooner (below normal keeps the game's
  own threads ahead, against stutter).
- New A/B switch, off by default: `LARP_DXIL_OPT=1` adds two shader clean-up passes (arithmetic that does not change
  inside a loop is moved out of it; more constants folded). Every shader is translated again when it is turned on.
- **"Object detail distance" now holds for the whole session.** The game reset its world detail scale about 40 s
  into a run (to 1.0, then 0.0), so a chosen value was ignored from then on and distant objects popped in at
  the default distance. The chosen value is now put back whenever the game replaces it (`object detail distance
  put back to ...` in the log). `LARP_LOD_HOLD=0` turns this off; nothing changes with the setting unset.
- **Ray tracing: rays never start behind their origin.** A ray whose start distance (t min) came out negative
  was traced as it was (undefined on the graphics card, and sometimes behind the surface it started from); it is
  now clamped to 0 at every translated ray query whose t min is not a constant of 0 or more, and a ray whose t min
  and t max are both negative (or whose t min is not a number) now counts as invalid, as one with t min above
  t max does. `LARP_RT_TMIN_CLAMP=0` turns it off.
- **Hair and see-through shadows: no more blocky or lit edges on NVIDIA** (larpcity PR #2586, aptenstudio). Eleven
  tiled shadow shaders now run the way other larp builds run them; with lamp shadows on Medium the old way lit the
  edges of hair. `LARP_TILED_SHADOWS=0` brings the old way back. Those shaders are prepared again once.
- **Blocky smoke, fire, blood and car-window effects fixed by default:** `LARP_INTERP_HIGH_HALF` (the 16-bit
  pixel interpolation written into the half of the register the shader names, with its clamp and output
  modifier) is now on unless `LARP_INTERP_HIGH_HALF=0`, as other larp forks ship it. Shaders are prepared again
  once.
- **Lamp and car-light shadows: fewer flat 16 x 16 blocks in horizontal bands, to check.** The pass that decides,
  tile by tile, whether a local light's shadow is traced or taken flat now runs as one console wave on NVIDIA
  instead of two halves each deciding for itself. Only that shader is prepared again.
  `LARP_LOCAL_SHADOW_CLASSIFIER=0` turns it off.
- **No more sheets of sand or seabed standing up through the water along the shore** (cards with 32-lane waves:
  NVIDIA). The terrain programs that feed the shore took a once-per-wave decision of the console lane by lane.
  The shader translator changed, so shaders are prepared again once. `LARP_EXEC_LOAD_SKIPS=0` turns the fix off
  (`=1` widens it to every program it can apply to, to test).
- **Fast camera turns no longer double or break up the player, the car and the background** with DLSS, Ray
  Reconstruction or frame generation. The game turned the camera it makes the motion vectors from only part of
  the way in a fast turn (above about 330 degrees a second), so the upscaler and frame generation were told the
  picture moved a fifth of what it did. That limit is now taken out (`hook: motion vectors follow the camera
  through fast turns` in the log). `LARP_TURN_LIMIT=1` leaves it in.
- **Water culling and the plane shot: idle shader lanes no longer read past their group memory**, which faulted
  the graphics card (an NVIDIA Xid 109 report, an out-of-range read in a GPU crash capture). Two shaders are
  prepared again. Off by default for now (`LARP_WATER_LDS_GUARD=1` turns it on): held back while water reports from
  the first 1.3 playtest build are looked into.
- **No more rectangles of sky on poles, trees and people while the camera pans past a bright sky** (sky blocks).
  The fog's reconstruction pass left some visible screen tiles out of its work each frame (the last row and
  column of its groups took their slots), and those tiles kept last frame's sky. Only that one shader is
  prepared again. `LARP_FOG_TILE_BOUNDS=0` turns the fix off.
- **Striped sky: two fixes to test, both off.** `LARP_THICK_SLABS=1` lays out 3D textures deeper than one tile
  block (the clouds' volumes) as the console does, every depth slab with its own whole mip chain; before, each
  mip's slabs were packed together and the second half of such a volume was read from the wrong bytes (straight
  seams through the clouds). It changes texture sizes, not shaders. `LARP_RESOLVE_VOLUMETRICS_WHOLE=1` runs the
  volumetrics resolve (fog and sky haze) as one 64-lane wave on NVIDIA instead of two halves each with its own
  list of fog volumes; only that shader is prepared again. The shader translator now also logs each program it
  translates in an approximate 32-lane form (`shader: wave64 program in an approximate 32-lane form`); the shader
  translator changed, so shaders are prepared again once.
- **Phone photos no longer black when the picture is drawn after the game asks for its copy.** The game asks for the
  photo's copy as it sets the photo up, and with how larp orders the game's work that could come before the
  photo was drawn (1.2.4.1 fixed only the copy reading a picture still being written). While the game holds the photo
  for reading, every later batch of work that draws into it now copies it again, so the game reads the finished
  picture, as on the console. `LARP_PHOTO_COPY_BEHIND=0` goes back to the one early copy. The log now says, for the
  first photos, whether the picture the game read was all black (`copies back: a readback item (a phone photo) was
  all zeros ...`, a WARN) or held a picture, with its size, format, HDR and frame generation.
- **DLSS frame generation (Streamline) after the map, the pause menu or a skipped cutscene.** Frame generation is
  off while the game shows no world (the map, the pause menu, loading) and comes back with the first world frame.
  Three things made it look stuck, or stay stuck, after that:
  - With the card's memory full, Streamline answers with a warning; the answer was thrown away, so the F9 panel
    showed only the game's own frames and the check for a stuck frame generation never ran. Now it is read.
  - That check (switch frame generation off for one frame and on again after 90 frames without generated frames)
    gave up after three tries for the rest of the session. Now its tries start again after every map or pause, and
    after the first three it keeps trying every 900 frames.
  - The `DLSS frame generation: running ... presented_each=1` line on the first frame back described the frame
    before it (made without frame generation). That frame is no longer read.
  New log lines: `DLSS frame generation: paused (map/pause: no world frame)` (or another reason: no camera, the
  card's memory, Streamline showing one frame), `DLSS frame generation: resumed after 2.3 s`, and a warning
  `DLSS frame generation: still off after 10 s of world frames (...)` with how many frames had each reason.
  `LARP_FG_RESUME=0` turns the fixes off (the log lines stay).
- **Textures placed where an older one of the same size was show themselves** instead of the old texture or
  black squares (seen at load-in): the game's view of such a texture now always makes its slot again. A
  candidate for the blue/purple speckles on foliage and roots at the waterline (issue 195); to test there.
  `LARP_PLACED_REMAKE=0` turns it off.
- **Audio no longer cuts out for split seconds with frame generation on.** The game's audio threads (the ones that
  mix a block of sound every few milliseconds) now join Windows' "Pro Audio" scheduling class, as our own audio
  decoder already did, so busy game threads and frame generation's presenting can no longer push their mixing late
  (`LARP_AUDIO_MMCSS=0` turns this off). The frame cap's waits (and `LARP_PRECISE_WAIT`'s) no longer spin a
  processor for the last 1.5 ms before every picture shown: they sleep on a high-resolution timer to 0.25 ms short
  and yield the rest (`LARP_SHORT_SPIN=0` for the old waits). The once-a-minute `audio, last minute:` line now
  counts gaps over 50 ms in the game's audio work and says whether frame generation is on (and at what multiple),
  and is a warning whenever a voice ran dry or audio work came late, so a log at `LARP_LOG=warn` shows it.
- **Reflections in 4 x 4 squares on water, boats and glass, fixed (shaders are prepared again once).** The graphics
  card's divide can come out one step high for some numbers, and where the game rounds the result to a whole
  number right after (its reflection tiles at some render widths, such as 1968), that one step became a whole tile.
  Those divides are now corrected; `LARP_RCP_ROUNDED=0` turns the fix off.
- **Over-bright hair with the sun behind a character, fixed: ray-traced lamp (local) shadows are Medium at least**
  (settings.ini, F10, the launcher's Ray tracing presets and the game's own menu). At Low, the game's own default
  for them, hair lost its self-shadow. The launcher's Low preset now keeps lamp shadows at Medium too. The hair
  shadow shaders keep their 1.2.4.2 form; `LARP_HAIR_SHADOWS=guarded` or `pairs` are two other forms to test.
- New switch, off by default: `LARP_SOFTWARE_RT=1` runs the ray-traced effects in software on cards without
  hardware ray tracing tier 1.1 (GTX 10/16, RX 5000, Vega) instead of leaving those shaders out; also on any card,
  to compare. Slow and untested on such cards. Without it those cards leave the effects out as in 1.2.4.2, and the
  log says so once.
- **A streaming race on the graphics card fixed:** pieces of the streamed geometry's buffers were mapped while the
  copy queue could still be writing them (a page fault on one AMD card). The mapping now waits for those copies;
  `LARP_TILES_AFTER_COPIES=0` turns it off.
- **To A/B, off by default:** `LARP_OWNED_SLABS=1` (the card's copies of the game's GPU memory placed in shared
  heaps instead of one buffer each: fewer 1-3 ms stalls on the render thread at loads and scene cuts),
  `LARP_LEGACY_MUL=fast` (a cheaper form of a common shader multiply; check the picture),
  `LARP_DSTORAGE_FILE_READS=2` (fewer game-file reads at once, for a hard disk or slow SSD).
- **AMD and Intel: a crash inside the graphics driver's shader compiler no longer closes the game; that one pipeline
  is left out and named in the log (#296).** The guard around the driver's compiler is on by default on AMD and
  Intel cards and off on NVIDIA; `LARP_COMPILER_GUARD=0` or `=1` forces it on any card, and the log's start says
  which (`compiler guard: on (AMD)`). `LARP_LOG_PIPELINE_COMPILE=1` (or a file's path) writes a line before every
  pipeline is compiled, so a crash the guard can't catch still names it.
- A shader-cache file written by another process at the same moment (the shader preparation and the game, or two
  runs) is used instead of failing; `LARP_STACKS` times too large to be durations no longer stop the stack dumps;
  the log names any other replacement shader folder that exists and lost to the one used.
- **Launcher: "Reset controls" now resets the whole keyboard and mouse section**: controls.ini, every setting in
  the section (sensitivities, invert, mouse look, keys mode) and a leftover bindings file, which was read instead of
  controls.ini and made the reset look like it did nothing.
- **No dark band on the right at DLAA on outputs wider than 3840** (issue 228). At 5120x2160 with DLAA the game
  rendered 4400 pixels wide (86%), and its lighting stopped about 4064 pixels in: the right ~8% of the picture was
  dark (ground and lighting, not the sky). The render size now stays at most 3840 wide as well as within 4K's pixels,
  for DLSS, FSR's native anti-aliasing and the game's own upscaler alike: 5120x2160 and 5120x1440 at DLAA render at
  75% a side, 7680x2160 at 50%; 3440x1440 and the smaller modes (Quality and below at 5120 wide) are unchanged. The
  log says `resolution     render size at most 75% of 5120x2160 a side, DLAA too`, and once
  `settings: upscaler_mode 100% makes no sense (...); using 75% a side at 5120x2160` when the mode is capped.
- **README, Building:** the replacement shaders are not in the repository and not distributed by it; what a build
  without `LARP_SHADERS_DIR` runs instead, and how to point a build at a copy (issue 199).
- **DualSense / DualShock touchpad press opens the map** on every connection (it already did over the pad's own
  reader; through the other controller path the touchpad did nothing).
- **Open the F10 menu from a controller:** hold L3 + Start (community contribution, PR #241).
- **The game's own crash reporter no longer sends crash dumps to the internet; the game makes no network requests.**
  After a crash the game wrote a full memory dump (30 to 50 MB) and tried to upload it with its settings and machine
  details. Its dump is no longer written, and every connection or name lookup the game asks for outside this PC is
  refused, with one log line per host: `network: the title's request to <host> refused (offline)`. larp's own crash
  lines in the log are unchanged. An old dump can be deleted by hand: `00000000-0000-0000-0000-000000000000.dmp` in
  the `7952987A\temp` folder under `LARP_DATA_DIR` (by default `%LOCALAPPDATA%\larp\data`), with the game's small
  `*.crash.log` files beside it. `LARP_TITLE_NETWORK=1` allows the game's network again (testing only).
- **Soft shadow blocks that grow over a session, to test: `LARP_FRAME_RESET_MINUTES=<n>`** (off by default). Changing
  the soft shadow setting clears the blocks because the game then rebuilds its render targets and passes; with this
  the game does that same rebuild every n minutes (1 to 600), with no setting changed, at the cost of a short hitch
  each time. `LARP_DEV=1` now leaves soft shadows at the game's own High (for testing; the guard holds them at Low
  otherwise).
- **A script extender / mod loader, started by larp itself.** The launcher's new **VISE** button (Game page) downloads
  its newest release, checks it against the release's checksums and unpacks only its own files into `bin\vise\`
  (your ini, scripts and mods are kept on an update; press it again to update). larp then starts it at launch:
  Luau scripts in `bin\vise\scripts\` (reloaded when changed), plugins in `bin\vise\plugins\`, file overrides in
  `bin\vise\mods\`, its menu on F4 or Insert. Its own keyboard-and-mouse plugin goes into `plugins\disabled\`, so
  larp's keyboard and mouse stay in charge. The **VISE mods** row (on when installed) or `LARP_VISE=0` turns it
  off; the log says `VISE loaded (version …) from …`, or why not.
- **Controller sticks work with native keyboard and mouse (`LARP_NATIVE_INPUT=1`)** (issue 240). Native input gives the
  game's movement, camera, menu and aircraft stick mappings sources of its own for the keys and mouse, and the pad's
  sticks no longer reached them: buttons, triggers and L3/R3 worked, walking, the camera and menu navigation with the
  sticks did nothing. The pad's sticks are now fed to those sources whenever no movement key is held (left stick)
  and the mouse is still (right stick). `LARP_NATIVE_PAD_STICKS=0` turns that off. Every 10 s while a pad is
  connected the log has an `input sticks` line with how far the sticks went at each step on the way to the game.
- **Green TV screens with "skip movies" on: in-world videos are no longer skipped.** `LARP_SKIP_BINK=1` (the
  launcher's "Skip logos and intros") and `all` skip only movies opened before the game world; a video that starts
  in the world (a TV screen) plays, where it stayed green.
- **Launcher: "Bring over from an older version" finds releases unpacked into folders of their own** (for example
  `Larp-dilih-1.2.4.1\larp-dilih-...\` beside `Larp-dilih-1.3\larp-dilih-...\`): the first-start offer looks one level deeper,
  and picking the outer folder works instead of being refused.
- **Launcher: bringing old shaders over is safe, and now says so.** A shader an update changed is made again, the
  rest are reused; delete `cache\` only to troubleshoot (a crash or missing objects right after updating).
- **Cards with less than 10 GB of their own memory show frame generation at 2x at most.** At 3x/4x (with Ray
  Reconstruction) an 8 GB card filled its memory and the driver reset it every few minutes. One log line says so;
  `LARP_FG_SMALL_CARD_ANY=1` lifts it for testing.
- `LARP_FILES_BUFFERED=1` (off by default, an A/B switch): the game's own file opens for reading go through
  Windows' file cache instead of bypassing it, so data read a second time comes from memory and the cache reads
  ahead. DirectStorage's handles keep their flags. The log says once whether the game opens files uncached at all.
- `LARP_CLIP_ONCE=1` (off by default, an A/B switch): with mouse look on, the cursor clip is set only when Windows
  no longer holds it, instead of at every input poll.
- **Ray Reconstruction: reflection hit distance, on by default** (`LARP_RR_SPECULAR=0` turns it off). Ray
  Reconstruction had no specular motion vectors and no specular hit distance, so it moved reflections with the
  surface they are on and they smeared while the camera moved. With the switch it gets the hit distance the game's
  own reflection trace computes (a small conversion pass, render size, the sky as 65504). It only acts with Ray
  Reconstruction on.
- **Soft shadows are held at Low** (settings.ini, F10 and the launcher): above Low the 16 x 16 blocky shadow tiles came
  back for players. A higher value is replaced by Low with one log line.
- **Smooth frame pacing no longer locks the game at 20 fps.** It measured its own waits as the game's frame time, so
  its limit only ever went up, to the 20 fps floor (frame generation multiplied that, nothing more). It now follows
  the game's own frame time and comes back down quickly after a loading screen.
- **F10 DualSense page** (StrangerIX's, with Darner's PS5 handling; every row live, each default the console's).
  The DualSense rows of the Controller page (adaptive triggers, trigger strength, haptics, light bar) moved here, and
  new rows join them (settings.ini keys in brackets):
  - **Quiet in menus** (`ds_menu_quiet`, on): no trigger effect, motor rumble or haptics on a PlayStation pad on the
    pause menu, map, loading screens, shops and the weapon wheel.
  - **Strength** (`ds_strength`, 0-10) and **Comfort** (`ds_comfort`, 10-100%): the PS5's vibration slider, and the
    share of all vibration felt (the trigger buzz gets half the cut). **Motor rumble** (`ds_motor_rumble`): the
    motors' share on a PlayStation pad.
  - **Haptics volume** (`ds_haptics_volume`, +8 dB), **Haptics boost** (`ds_haptics_boost`: quiet engine, road and
    water haptics lifted), **Haptics softening** (`ds_haptics_softening`: loud hits 6-9 dB softer), **Plane
    turbulence** (`ds_turbulence`). The haptics also come about 25 ms sooner (`LARP_HAPTICS_MS`, default 10) and are
    bent, not clipped, when loud.
  - **Trigger resistance** / **Trigger buzz** (`ds_trigger_resistance`, `ds_trigger_buzz`): the PS5 version's two
    Adaptive Triggers switches.
  - **Triggers: cars / motorbikes / boats / planes / bicycles** (`ds_triggers_cars` ...: -4..+5 steps on the game's
    own brake point and notch) and **Triggers: on foot** (`ds_triggers_on_foot`: -3..+4, in proportion).
  - **Speed limit notch** (`ds_speed_limiter`, on) and **Brake click (L2)** (`ds_brake_click`, off).
  - **Debug log** (`ds_debug_log`, off: effects, rumble, haptics and trigger pull in the log, F8 marks) and **Debug
    pictures** (`ds_debug_pictures`, off: small time-stamped screenshots in `data\ds-shots`, on this PC only).
- **Fewer multi-second freezes from pipelines compiled in play:** Prepare shaders (`larp precompile`) now also
  makes the quad mask variants (dithered fades) of every used pipeline and of the pipelines drawing to the targets
  such variants are asked on (the G-buffer), not only those a run already asked for; the start makes the used
  ones' variants for their blobs. One such variant compiled from scratch in play held the driver 8 s and stalled
  every other pipeline load behind it. Each pipeline compiled from scratch in play is now one log line ("compiled
  from scratch in play"). `LARP_SCRATCH_ASYNC=1` (off by default): in play, a variant without a blob is drawn
  without its dither for the session instead of compiled.
- **Sound with a virtual audio device as the default:** when the game's spatial audio setup fails on the default
  playback device (a virtual audio router, or a device that refuses spatial audio), it is tried again in stereo,
  then on the other working playback devices, headphones first, instead of the game running silent; the log names
  the call that failed.
- **`LARP_SUBMIT_TIMES=1` says more:** the texture-streaming part of a submission is split into the kept store's look,
  the copies and the slots made again, with a "mip handles a frame" line of their counts, and the copy queue's taking
  into its owned and heap parts, to find where slower CPUs lose time in the submit path.
- **Submit path, buffers the game keeps open for writing:** `LARP_OPEN_SEND_ONCE=1` (off by default, to A/B) sends
  such a buffer up once per submission rather than once per list that used it, and skips it when the game closed it
  since. A new line every 5 s, "whole-buffer uploads a frame", gives the count and MB of whole-buffer uploads by
  cause, so player logs show what they cost. Diagnostics builds split the memory-map phase "card copies sent up" into
  texture uploads, copy-queue copies, the lists' send and after; it had counted all of them.
- **Three switches to A/B test, off by default** (README "larpcity/larp v1.2.6-rc.1 ports"):
  `LARP_RESIDENCY_PRIORITY=1` (Windows pages out cold streamed textures before the frame's own targets on cards
  short of memory), `LARP_DESCRIPTOR_STRIPES=1|2` (more locks behind descriptor writes) and
  `LARP_TEXTURE_AT_CACHE=1` (a per-thread memory of placed textures, fewer shared locks). Not measured here yet.
- **F10 World page** (Skodar's, from his larp-dilih 1.2.2; game build 1.0.2.1 only, each at its default leaves the
  game's own):
  - **Weather** (`weather`, `LARP_WEATHER_SET`) and **Season** (`season`, `LARP_WEATHER_SEASON`): sets a weather now
    the way the game's scripts do, in a season's version; a mission's own weather is left alone and yours comes back
    after it. **Weather lasts** (`weather_hold`, `LARP_WEATHER_HOLD`, 30 min of play by default, or until cleared)
    and a **Clear weather** row that gives the weather back to the game's cycle at once. The weather fix's 2-minute
    free-roam watchdog no longer drops a weather chosen here.
  - **Time of day** (`time_of_day`, `LARP_TIME_OF_DAY`): sets the clock to an hour once (again after a save loads
    its own time). **Day length** (`day_length`, `LARP_DAY_LENGTH`): 0.1x to 2.0x the game's 2-hour day.
  - **Field of view** (`field_of_view`, `LARP_FIELD_OF_VIEW`): 0.70x to 1.40x the game camera's own, third and first
    person, never wider than 75 degrees vertical; DLSS gets the changed field of view.
  - **Hide cursor** (`hide_cursor`, `LARP_HIDE_CURSOR`): no mouse cursor over the game's window, menus and map too.
- **The game's hidden menus, back** (`LARP_GRAPHICS_MENU=1`; off by default since 1.3 final; launcher row "Game's hidden menus"; game
  build 1.0.2.1 only; ReTerryDavis's ReVIctory): the game's own **Graphics** and **Dev** settings tabs, with English
  labels where the game has none; the hidden **First-Person control settings** (field of view, head bob, auto-level,
  ...); the game's own **FPS / CPU / GPU counter** as a Dev tab row (off at each start; F1/F9's panel is unchanged).
  The game's Mouse Sensitivity sliders and HDR switch stay hidden: larp's own mouse sensitivity and HDR are the ones.
  Settings set in F10 or settings.ini still win over the Graphics tab, and the shadow limits hold.
- **First Person in the View button's cycle**, with `LARP_VIEW_FIRST_PERSON=1` (off by default, its own switch, not
  the hidden menus'): Close, Medium, Far, First Person, Close (in a vehicle in place of the hood view); the View button
  again leaves it. In a vehicle the first-person camera sits at the driver's head instead of the seat cushion, for
  F7's first person too (always).
- **First person:** the game's own view is kept for 2.5 s while getting in or out of a vehicle (no swinging camera),
  and in a vehicle the mouse turns as fast as on foot (Skodar's).
- **Pipeline chunks: the Atlas, on by default with the chunks (`LARP_CHUNKS_ATLAS=0` off, `only` library-less):**
  a second source of what to make ahead: per 25 m cell, the pipelines of the map objects placed there, so places
  never visited are made ahead too. Its two tables are built into larp.exe (compressed; for game build 1.0.2.1,
  not used with another exe): nothing to set up. Tables placed in the pipeline cache folder (`atlas-cells.txt`,
  `atlas-effects.txt`) are used instead of the built-in ones; one log line says which (`pipeline chunks: atlas
  tables: embedded (built <date>, ...)` or `from <folder>`). Also: pipelines made ahead and never asked for leave
  the `LARP_CHUNKS_MAX` budget once out of range, and a listed pipeline handed to the chunks moves up the queue.
  README "Pipeline chunks".
- **Pipeline chunks, on by default (`LARP_CHUNKS=0` off):** pipelines made ahead by where the player stands.
  Learns which pipelines are first asked for in which 25 m x 25 m x 8 m cell of the world (the player's position
  read from the title's globals, Xbox Series master build only) and makes the pipelines of the cells around the
  player before the title asks; a general set is made at the menu, place-bound ones are released 300 m (on foot)
  / 400 m (in a vehicle) away and made again on return. With it on, the used list's graphics pipelines are made
  by place instead of all at the menu. The release rules are not tested in a long session yet. From the
  pipeline chunks package (larp v2.1.3 based, 2026-12-07), given by the owner; README "Pipeline chunks".
- **CPU work, off by default (each its own switch, README "Memory and the submit path"):** owned-memory checks
  without a lock (`LARP_OWNED_LOCKFREE=1`) and heap range checks without a lock (`LARP_HEAP_RANGES_LOCKFREE=1`),
  from DelusionFix (DelusionalWizard); the kept-view sweep over a list of entries (`LARP_KEPT_LIST_SWEEP=1`, GIMZZY).
- **Fewer allocations (on):** the packed index header read once and the block records' buffer reused (`bvh.rs`), the
  draw scratch keeps the byte views a stage reads (`draw.rs`) (GIMZZY).
- **Hitch log (on, `LARP_HITCH_MS`, 50 ms by default):** a gap of 50 ms or more with no picture shown is logged
  with what the layer did meanwhile (pipeline waits, DLSS and frame generation features made), or that it did
  nothing (larp-frontier RC1).
- `LARP_CHUNKS_ACTIVE=1`: first-ask counts (`pipeline chunks: since the start`) and the timeline and usage
  lists, with or without the chunks.
- **Audio: reverb crackle fixed (#233)** (`LARP_AUDIO_REVERB_OVERLAP`, on; `=0` gives 1.2.4's reverb): the reverb
  dropped the part of each 21 ms block's echo that carries into the next block, so the reverb jumped at every block
  edge, heard as small cracks and pops wherever there is reverb. Each block now adds the carried part. The log's
  first DSP lines name where the game's reverb data sits (`layout`, `late_share`).
- **Lamp shadows above Low, fixed, on by default** (`LARP_SHADOW_ATLAS_LAYOUT=0` turns it off; #236, #180). Above Low the
  game keeps each lamp-shadow pixel as a 6-bit visibility with a 2-bit history count on top, and the lighting reads
  the whole byte as the visibility: shadowed pixels with a settled history came out 75 % lit (16 x 16 blocks) and
  pixels whose history had just restarted came out dark (trails behind moving people and cars). With the switch
  every pass that writes or reads those shadows keeps the count in the low bits instead, so the lighting reads the
  visibility. This also covers the four passes our earlier fix left out (the full-rate trace, the packed denoiser
  and the two screen-space passes).
  The shader cache is translated again for two programs when the switch is turned on or off.
- **From gamingwithhomie/larp v1.2.0:**
  - **Shader translation fixes** (the first start recompiles the shader cache once): the shadow and raster
    tile classifiers read and write their tile tables as integers; integer image loads, permlane/bitwise
    typing, descriptor joins after a per-lane skip, heap-picked buffer atomics, RayQuery skips procedural
    primitives. (Upstream's lane pairs for `CS_ShadowRenderTiledMiscCB` are left out: here that program
    keeps its stripped form, which ended the tiled shadow blocks.)
  - **Faster shader translation**, same output.
  - The queue answers suspend/resume (no warning on exit); DualSense triggers are released on connect and
    disconnect; `LARP_HDR`, `LARP_TRAINER` and `LARP_PRELOAD` are read with spaces trimmed (`LARP_PRELOAD`
    now only `1`, `on`, `true` or `yes`).
  - Opt-in, off by default: `LARP_COPY_MEMO=1`.
- **Long play: two switches against the slowdown after about an hour** (both off by default, for testing). Views of
  per-frame memory each kept a shape for the whole run until the shapes were full, and from then on every such view
  was kept in a table that only grew (memory up, frame time doubled after about 70 minutes).
  `LARP_VIEW_SHAPES=1` names those views by a ring of slots, each taken again after 300 frames unused, instead of a
  new shape (`LARP_VIEW_SHAPES_FRAMES`, default 8: frames a shape must recur in before it gets a number).
  `LARP_OWNERLESS_VIEWS=1` keeps at most 1,048,576 entries of views without a resource, the oldest freed (or
  `=<n>` for n); the minute memory line (`LARP_MEMORY_LINE=1`) counts them.
- **Pipeline cache: the writer's queue capped** (`LARP_BLOB_QUEUE_MB=1` for 128 MB, or a number of MB; off by
  default): past it a new pipeline is not written to the cache this run instead of the queue growing while the disk
  is slow; the end-of-run counts line says how many. Precompile waits for room instead.
- **Idle upload memory given back** (`LARP_UPLOAD_TRIM=1`, off by default): upload buffers of buffer objects and the
  fed heap that no upload used for 5 seconds are released once a second.
- **Snapshot pool kept to 64 MB** (`LARP_SNAPSHOT_POOL_CAP=1`, off by default): the pool of buffer snapshots keeps at
  most 64 MB (512 MB before, with the largest buffer always kept).
- **Dynamic depth bias** (`LARP_DYNAMIC_DEPTH_BIAS=1`, off by default, test only until shadows are checked on
  screenshots): on cards that support it, shadow pipelines that differ only in their depth bias share one pipeline
  and the bias is set per draw, so fewer pipelines are compiled.
- **Copy queue switches against stalls while panning** (all off by default): `LARP_EARLY_COPY_KICK=1` sends the
  waiting uploads to the copy queue at the start of a submission, so the bus copies while the CPU prepares the rest;
  `LARP_DIRECT_COPY_KB=<kb>` (or `all`) copies a submission's uploads of up to that size on the graphics queue
  itself, with no wait for the copy queue, and streamed geometry's copies right behind their tile mappings;
  `LARP_COPY_QUEUE_HIGH_PRIO=1` makes the copy queue high priority. The copy line in the log (with
  `LARP_CARD_TIMES`) counts them.
- **Game speed held at a 40 fps cap** (`LARP_RATE_FLOOR=1`, off by default): the frame clock never ticks faster than
  the `frame_rate` cap. At 40 the game asked for a 60 Hz clock, so light scenes could run 1.5 times too fast;
  cutscenes slower than the cap are untouched.
- **Kept textures leave whole heaps** (`LARP_KEPT_BY_HEAP=1`, off by default): when the card's budget asks for room,
  kept textures are dropped from the emptiest texture heap first, and a heap holding only kept textures is emptied
  whole so its memory can go back. Without it the oldest go first, as before. **Best fit** (`LARP_TEXHEAP_PACK=1`,
  off by default): textures are placed in the tightest free space of the texture heaps.
- **Fed heap: bytes copied outside the lock** (`LARP_HEAPFEED_UNLOCKED=1`, off by default): the title's announcements
  queue their copies under the feed's lock and copy the bytes after letting it go, in the same order; each
  submission waits for its batch's bytes. Not with `LARP_HEAPFEED_SHARDS`.
- **Global tables under 64 locks** (`LARP_GLOBAL_TABLE_LOCKS=64`, off by default, test only): the first bind of a
  global table each frame takes the lock of its block's stripe instead of one lock for all, so binds of different
  blocks no longer wait for each other. A nested bind that cannot get its lock in time binds without it (one
  warning line in the log).
- **The mouse cursor hides while you play with a controller** and the game window has the focus (any window size, not
  only fullscreen). Moving the mouse, a click or a key shows it again; `pad_hides_cursor = off` keeps it.
- **Soft shadows are held at Low** (settings.ini, F10 and the launcher): above Low the 16 x 16 blocky shadow tiles came
  back for players. A higher value is replaced by Low with one log line.
- **Smooth frame pacing no longer locks the game at 20 fps.** It measured its own waits as the game's frame time, so
  its limit only ever went up, to the 20 fps floor (frame generation multiplied that, nothing more). It now follows
  the game's own frame time and comes back down quickly after a loading screen.
- **Frame-rate caps above 60 work.** `frame_rate` now offers 72, 90, 100, 120, 144, 165, 180, 240 and 300 besides
  30, 40 and 60 (settings.ini, F10, the launcher; `LARP_FRAME_RATE` is held to 30-300). The game's own frame interval
  stops at its display mode's refresh, so a higher cap never reached its clock; larp's clock now runs at the cap.
- **The frame-rate cap in settings.ini, F10 or the launcher is no longer overridden** by a `LARP_FRAME_RATE` a
  launcher or script set: the variable now applies only while the file's `frame_rate` is `default`.
- **G-SYNC / FreeSync screens no longer run at half rate**: `sync_interval` left at `default` is now 1 where the screen
  has variable refresh (the game's own 2 halved its frame rate). A value chosen in F10 stays; `LARP_NO_TEARING=1` turns
  variable refresh off and keeps the game's value.
- **A resize keeps the swap chain's back buffers** (a Skodar swap chain made with three was resized to two after the
  frame generator was changed in F10). New `LARP_SWAP_BUFFERS=2..4`: at least that many back buffers.
- **Typed buffer views near the start of the game's graphics heap are no longer left empty.** Such a view that did not
  begin on an element of the heap's copy had no buffer to be made on and read zeros (the log's `buffer view: not on an
  element of its host copy, left null`); the copy now lies 960 KiB into its heap, so one can. `LARP_FED_LEAD=0` turns
  it off.
- New A/B switches, all off by default: `LARP_SUBMIT_LEAN`, `LARP_HEAPFEED_COALESCE`, `LARP_PICKS_SAME` (less CPU in the
  submit and copy paths), `LARP_SWEEP_BEHIND` (no forced idle of the card every 5 s), `LARP_RELAY_PRIORITY`,
  `LARP_PRECISE_WAIT`, `LARP_FG_PACE_SMOOTH` (frame pacing), `LARP_FUSED_COMPOSITE` (one draw for the picture and the
  interface where the picture is stretched) and `LARP_STAGED_FENCE` (for testing missing textures). See the README.

- New A/B switch from dsvk/bandaid, off by default: `LARP_MESH_WARM=1` draws each mesh pipeline made in play once,
  on the worker that made it, into a list that never runs, so the driver compiles it there and not at its first
  real draw (bandaid traced 0.8 s and 2.9 s frames to that compile).
- New A/B switch from dsvk/bandaid, off by default: `LARP_TEX_AHEAD=1` makes a streamed texture on the storage worker
  that read it, before its upload is queued, instead of inside the next submission (under its lock).
- New A/B switch from dsvk/bandaid, off by default: `LARP_D3D12_BACKGROUND=0` switches off the D3D12 runtime's
  background shader work (the driver recompiling shaders on its own threads for minutes after they were made).
- New A/B switches from dsvk/bandaid, off by default: `LARP_QOS=high` (Windows never throttles the game's execution
  speed, so its threads are not parked on efficiency cores when the window is covered or only visible) and
  `LARP_ARENA_KEEP=<MB>` (up to that many MB of streamed memory given back stay committed, saving a decommit and a
  fresh commit at each hand-out).
- New A/B switch from dsvk/bandaid, off by default: `LARP_VIEW_PASS_AHEAD=1` makes the once-a-frame pass over the
  view heap's buffer views (8 to 11 ms in bandaid's traces, on the title's first list of the frame) on a thread of
  its own, starting at the present, and sends it first in the frame. The log's `view pass ahead` line shows how
  often a submission still waited for it.
- New A/B switch from dsvk/bandaid, off by default: `LARP_TRIM=1` leaves out two clock reads inside the fed heap's
  lock at every announcement (about 8,500 a frame), kept only for a log figure.
- **Nine fixes from our earlier runtime, for A/B testing (all off by default; nothing changes with them unset):**
  - `LARP_CRASH_GUARD=1`: a fault inside a crash report is said in one line and not reported again, and the
    first report of a fault reads the stack's return addresses without unwinding it. Before, a fault inside
    Windows' own unwinding could report itself over and over until the stack ran out, and no report was left. The
    first report also names the thread's exception just before it.
  - `LARP_INPUT_HISTORY=<8 to 4096>`: how many controller readings are kept for the game to look back through
    (32 before; the earlier runtime kept 256). With sticks moving, 32 readings last about a quarter of a second, so
    in a frame longer than that the game could ask for readings already dropped and lose presses.
  - `LARP_KEEP_AWAKE=1`: the screen stays on and the PC awake while the game runs. Controller input does not count
    as use for Windows, so the screen could go dark during long drives with a pad.
  - `LARP_HOST_LOAD_UNLOCKED=1`: a Windows library the game needs for the first time is loaded without holding our
    lookup table's lock, so a thread starting at the same moment cannot deadlock with it (a hang the game could not
    even quit from).
  - `LARP_STAGE_PER_WRITER=1`: a prepared game image is written through a temporary file of its own, so two starts
    at once (a double click, a precompile beside the game) cannot spoil each other's copy.
  - `LARP_NET_CLEAR_RESULT=1`: a blocked online address lookup also clears the result it hands back, as Windows
    does when a lookup fails, so the game cannot free a stale pointer.
  - `LARP_NAN_EXACT=1`: float compares in translated shaders tell a NaN by its bits, so a driver's fast math cannot
    drop the NaN case (the earlier runtime's notes tie that to dark blocks that grow in temporal filters).
  - `LARP_CVT_SATURATE=1`: float-to-integer conversions in translated shaders are clamped first, so they are never
    out of range whatever the driver does with one.
  - `LARP_RT_TMIN_BIAS=1` (or `<relative>,<metres>`): ray-traced rays start a little way off the surface,
    further from the world's centre, against speckled self-shadowing on roofs and eaves. Not proven in a run.
  The three shader switches are part of the shader cache's key; the translator changed, so shaders are prepared
  again once.
- **Two picture tests from our earlier runtime, off by default, each needing one test run first:**
  - `LARP_AMBIENT_BAND=1` (the bounce light set the owner liked there: `0.7,1.5` with `LARP_AMBIENT_CHROMA_SCRUB=1`):
    the ray-traced bounce light is held within a band around an estimate made from what is on screen, so blobs of
    shade, leaked sparks and black rooms go while its detail stays. Where the game's images sit in its tables was
    taken over from the earlier runtime and confirmed by a log run; `LARP_AMBIENT_BAND_LOG=1` lists them
    (`LARP_AMBIENT_BAND_VIEWS` moves them).
  - `LARP_NAN_COUNT=1` names, every 5 seconds, the shader programs that store NaNs (broken pixel values that show as
    black specks or dark smudges), by hash and name, and how many a frame; `LARP_NAN_SCRUB=<those programs>` (or `auto`, the two the
    earlier runtime found) stops the NaNs where they are made in those programs.
- F10: rows that do nothing with the current settings (e.g. Upscaler mode with the upscaler off) are greyed out and no
  longer flash the screen.

## 1.2.4.2 (2026-12-08)
- **DualSense: adaptive triggers, R2 notch, PS5 rumble and the game's light bar also for a pad connected after the
  start** (#239). They came on only when a DualSense was listed when the game started, so a pad plugged in later, or
  a Bluetooth pad that woke late, got none. Now the hooks wait in standby and come on when a DualSense (USB or
  Bluetooth) connects, and go off again when it goes. The log says once, and again on change, whether trigger
  effects are sent and whether the write to the pad (HID or `SDL_SendGamepadEffect`) went out.
- **Launcher: Skodar and DLSS frame generation are no longer forced back to FSR on RTX 20/30 cards with the MFG
  Unlocker on.** The game asks NVIDIA's driver, which says yes with the unlocker, and still falls back to FSR frame
  generation by itself when it says no. Before, the launcher reset the choice to Automatic by the card's name.
- **Keyboard: button prompts name the key of the situation you are in.** A prompt showed one key for every
  situation (on-foot keys first), so it could say Shift in a menu where Enter is the key, or Space at a petrol pump in
  a car. Now on foot, in a car, in menus, the weapon wheel and so on each show their own keys.
- **Keyboard: Q refuels and repairs at a petrol station** (#230). The pump wants the controller's X button, and no
  driving key pressed it. New `[vehicle]` line in controls.ini: `refuel = Q | held`.
- **Keyboard: a leftover "Mouse and keys" (bindings.ini) path no longer turns off mouse look** (#231). When that file
  does not read (for example it is a controls.ini), larp says so in the log and uses controls.ini with 1:1 mouse look.
  The launcher clears a path whose file is gone, and the empty row now reads "(not set: controls.ini)".
- **Keyboard: more keys from #231.** Enter and Backspace confirm and go back on the phone and keypads (controls.ini
  `[general]` `pad_a = Enter`, `pad_b = Backspace`; they are the controller's A and B everywhere, so on foot
  Enter also runs and Backspace is melee). Q switches between weapons and items in the weapon wheel
  (`[tab_menu]` `switch_tab = Q`). `pad_*` and `dpad_*` lines (any controller button, the D-pad too) now work in
  every section of controls.ini, `[general]` included.

## 1.2.4.1 (2026-12-08)
- **Fixes a crash after about an hour on large graphics cards: video memory kept growing.** On a 24 GB card the
  memory used went from 14 GB to over 20 GB in 40 minutes and the game crashed (device removed) after 100 minutes.
  Three things changed:
  - The cache of texture detail the game let go is now capped on every card, at a 24th of the memory target
    (128 MB to 1 GB; about 870 MB on a 24 GB card). Before, cards over 12 GB had no cap and it grew by 6 GB or more.
    `kept_auto_cap = off` (`LARP_KEPT_AUTO_CAP=0`) turns the cap off; `kept_textures` or `LARP_KEPT_MAX_MB` set your
    own, which also works when Windows reports no budget for the card (larpcity/larp #2544).
  - Empty texture memory blocks kept for reuse are given back once the card is over 85% of its budget (before: only
    past 94%, so up to 8 GB could stay held).
  - The memory watch no longer trims a card that is simply full: it trims only past the card's budget
    (`LARP_MEM_TRIM_PCT=90` for the old point), and "Memory running low" needs 3 looks in a row (from DelusionFix).
    Its 10-minute log line now says what acted: what the texture cache's cap and the budget dropped, how often empty
    blocks were given back, and the trims.
- **TV screens and textures no longer flash green while loading** (setsumi-vrc, larpcity #1818): a texture not
  loaded yet shows plain grey instead.
- **Phone photos are no longer black** (laranjeirajulianoo, larpcity #2259): the copy that saves a photo waits for the
  finished picture.
- **Screen gradient can't be turned off for now: it broke the sky around the sun (#203).** The launcher's row is held
  On and `LARP_NO_SCREEN_GRADIENT=1` is ignored (one log line) unless `LARP_DEV=1`.
- `LARP_RT_NARROW_BARRIERS=1`: the ray-tracing instance table waits for all the game's writes again (funk-larp
  13fdf3c31); off by default, unchanged.
- **Keyboard: E gets in and out of vehicles** (and interacts on foot; F still works too). Shift sprints and Space jumps, as before.
- **Launcher: DLSS no longer locked on PCs with two graphics cards** (an Intel Arc laptop with a docked RTX showed
  "RTX cards only" and was held on FSR): it now looks only at the cards Windows reports present and working, and
  takes an NVIDIA RTX among them first.

## 1.2.4 (2026-12-07)
- **Frame generation on every NVIDIA card:** RTX 20/30 get FSR frame generation with DLSS upscaling (and Ray
  Reconstruction); GTX cards get FSR upscaling and frame generation. DLSS or Skodar frame generation chosen on a card
  that cannot run it (it needs an RTX 40/50) now gives FSR frame generation instead of none, in the game, the F10 menu
  and the launcher, whose lists mark those choices "RTX 40/50 only" (DLSS upscaling "RTX cards only" on GTX).
- **NVIDIA CVV is no longer an option** (launcher, F10): it measured slower than Windows' GPU upload heaps (23.3 against
  25.5 fps). `LARP_CVV` now needs `LARP_DEV=1`.
- **Launcher: MFG Unlocker button** (Frame generation page): downloads the latest MFG Unlocker
  (github.com/dashdogy/MFG-Unlocker, MIT, not part of larp), checks the zip and the DLL against the release's
  SHA256SUMS.txt, installs it as `bin\mfg\winmm.dll` and turns the MFG Unlocker row on. Press it again to update.
- **Launcher: bring over from an older version**: unzip an update into a new folder and start its launcher; it
  offers to bring over the older folder's settings and saves (`data\`, copied), shaders (`cache\`, moved on the same
  drive, else copied with a progress bar) and your own `controls.ini`. Also on the Folders page. What it replaces is
  kept as `.before-carry-over-<date>`; nothing in the old folder is deleted.
- **Keyboard and mouse, better defaults:** keys that pressed nothing now work: holster (X, a tap of LB), objective
  (G, D-pad Down) and ducking in a car (Ctrl). Keys that pressed the wrong thing are fixed against the game's own
  actions: detonate (J) is D-pad Right, the radio menu while driving (R) the D-pad Left vehicle menu, headlights (L)
  a tap of B (D-pad Right did nothing), switch shoulder while aiming (E) D-pad Left (it took cover), the weapon
  wheel's mouse wheel steps through items, and the parachute opens on A with its brakes on the triggers.
- **Cycling has its own keys:** on a bicycle the [bicycle] section of controls.ini is used (before: [vehicle]).
- **Mouse sensitivity per situation:** besides the look sensitivity, one for aiming, one for vehicles and one for
  aircraft (times the look's), in controls.ini, settings.ini, the F10 menu's Controller page (taken at once) and
  the launcher (look, aiming, vehicle). The lowest is now 0.1, for mice of very high DPI.
- **Mouse wheel:** one press a notch, 150 ms apart, so a fast scroll no longer runs notches together; high-resolution
  wheels count whole notches.
- **Left click shoots; melee is V:** on foot a left click no longer shoots and punches at once. The keymap's old way
  is an option: `melee_on_mouse1 = with_shoot` in controls.ini, or the launcher's "Left click on foot: Shoot and
  melee".
- **Set the game's control scheme to Classic** (Settings > Controls > Control scheme) for keyboard and mouse: the
  keys are laid out for it, and larp can neither read nor change the game's scheme. The launcher's Keyboard and
  mouse section and its key-bindings list say so.
- **Native keyboard and mouse (experimental, off by default):** the game's own controls can read the keys and mouse,
  as on a PC, instead of a stand-in controller (Night6767's native-truekeys; launcher: "Keys reach: The game",
  or `LARP_NATIVE_INPUT=1`). larp makes its bindings from your controls.ini; what it cannot bind natively stays as
  before. Not tried in play in this build yet.
- **Launcher, Controls page:** a "Keyboard and mouse" section with the mouse rows, the new sensitivity and left-click
  rows, the key-bindings list of every situation (the built-in keymap with your controls.ini over it), and buttons to
  open controls.ini (made from the default if missing) and to reset it to the default (your file kept as
  controls.ini.bak).
- **Launcher: a sidebar of pages** (by sozialamt, #222): Game, Display, Upscaling, Frame generation, Picture,
  Controls, Folders and Advanced in one smaller, darker window (the Advanced window is gone); each page's entry shows
  what it is set to. No setting, value or default changed, and settings.ini's lines keep their order.
- **NVIDIA: black, grey or flickering objects fixed.** Cars, signs, faces, terrain and trees that turned black or grey
  or flashed on NVIDIA cards, more and more the longer you played, now keep their look. The driver handed some pixel
  programs an older draw's values; larp now reads those values in a way the driver cannot get wrong (one extra read
  per program, NVIDIA only). Shaders are translated once more on the first start. `LARP_NV_USER_ZERO=0` turns it off
  for comparing. Ported from larpcity/larp#2811 by cafeoh, tests by PoPoGH (#3112).
- **Heap ahead on by default** (`LARP_HEAP_AHEAD`, `0` turns it off): the next buffer heap is made on a worker
  before a pool runs out, not on a game thread at that moment. On the porch bench it won both interleaved pairs:
  33.3 against 31.7 fps on average, and about half the long frames (1.1 against 2.3 a minute).
- larp.exe and the launcher now have the DILIH logo as their icon (the F10 menu's ember drop mark on graphite), in
  Explorer, on the taskbar and in the title bar of the game's and the launcher's windows. It is drawn from code at
  build time (`apps/larp/src/icon.rs`); no image file is kept in the repository.
- **Safe settings:** the game never runs on a setting known to break it or one that makes no sense, from
  settings.ini, F10, the launcher, the game's own menu, `LARP_*` variables or `larp run` options; the nearest safe
  value runs and the log says so once (README, "Safe settings"). `LARP_NVIDIA_SHADOW_REPLACE=1` (blocky shadows)
  and `LARP_AMD_GLASS_PREPASS=1` (AMD crash) now need `LARP_DEV=1`; out-of-range variables are held to their range;
  frame generation is off while the upscaler is off; DLSS, DLSS/Skodar frame generation and Reflex choices are not
  offered on cards without them; memory budgets under 1536 MB or above the card's memory are corrected.
- **Any resolution:** `resolution` is now in settings.ini, the F10 Display page and the launcher (Auto, larp's
  sizes, the display's modes, Custom). `auto` (larp.exe's default) is the display's desktop size; any WxH from
  1280x720 to 8K works, with 16:10, 21:9, 32:9, 5K and 8K listed; odd sides are rounded to a multiple of 8, 4:3 and
  5:4 shown as 16:9 with bars, and every size but the game's own five becomes a native display mode. Above 4K the
  render size stays within 4K's pixels. The back-buffer pool has one owner, sized per output (no more "back-buffer
  pool size not patched" warning). Shorthands (`1440p`, `4k`) after TrinityForever15; every custom size native after
  Tom Stefanou; the indirect split's tests from Testarossa. See README, Resolutions.
- **Fed heap: announcements under several locks** (`LARP_HEAPFEED_SHARDS=<n>`, 2-16, off by default): the title's
  cache write-backs and draw records queue their copies to the card under n locks by 64 KiB stripe of the heap
  instead of one lock every title thread waited for (about 10 ms of CPU a frame spent waiting in a 60 s sample at
  the bench spot). The copies of each byte keep their order; the card buffer ends the same.
- **Faster inflate for streamed data** (`LARP_INFLATE=fast`, off by default): DirectStorage's zlib streams inflated
  by libdeflate (libdeflater, Apache-2.0; libdeflate, MIT; built from C) in one call into the destination instead of
  zlib-rs (about 7 ms of CPU a frame on the dstorage threads at the bench spot). Same bytes and the same failures.
- **Binds: fewer list notes** (`LARP_BIND_FAST=1`, off by default): a bind back to a pipeline its list already had
  skips telling the list its name and keeping it and its root signature again. Unconditional: a host list remembers
  the 32 copies it held last instead of 8, so binds find them without the list's lock more often.
- **NVIDIA shader heap sized properly** (against 0x887A0005 device-removed crashes): the driver profile setting
  0x001ABC0F is a heap size, not a flag. It is now 2048 MiB on cards with 12 GB or more and 1024 MiB below (as
  larpcity's `nv-profile --mb`); a larger size set on purpose is kept, and the 1536 / 3072 MiB that earlier builds
  made by OR-ing 1024 MiB into an existing value are put right.
- **Blocky shoreline water fixed, on by default** (`LARP_WATER_CLEAR=0` turns it off; picture clean and speed unchanged
  in four interleaved porch runs). **Picture switches for player reports on 1.2.3:** `LARP_WATER_CLEAR` zeroes the shallow-water
  simulation's targets (water set A) on the card where the title clears them through CPU pointers that here reach
  only readback buffers; they kept whatever their memory held, and the simulation around the player and near the
  shore started from that (DelusionFix v1.6.0, the clear by larp-dan). `LARP_NO_VIGNETTE=tint` leaves out the
  vignette's darkening but keeps its radial edge colour, the suspect for focus mode's missing waves with Vignette:
  Off (`1`, the launcher's Off, leaves out both as before).
- **Store fix: an add-on or store query could read past a table and crash or misbehave** (Skodar, larp-dilih 1.2.2
  Skodar build): the offline store now answers the five result calls it lacked (consumable balance and
  fulfillment, purchase, redeem and product pages) with the store's offline error, as the calls before them do.
- **Shaders are prepared before play:** Play first makes the game's shaders and pipelines with the game closed, on
  every core, in a "Preparing shaders" window with a progress bar and the time left, then starts the game. It runs
  only when something changed (first install, a larp, game or driver update, other settings, new pipelines the last
  session used) and returns in about 3 seconds otherwise; Cancel plays right away. The first session after a fresh
  install still makes its pipelines while it plays (they need what a run records); every Play after it makes them
  first. Setting: Advanced > Prepare shaders and F10 > Display (auto, on, off).
- **Crash fix: lower resolutions no longer end the game at start** (a breakpoint, 0x80000003, at title+0x247af2d,
  seen in a player's crash log): the title's back-buffer pool breaks when smaller back buffers leave more than 2 MiB
  of it unused; that check is removed and the pool raised to 192 MiB (Bad3r, from larp-linux 9a1a24e).
- **Dynamic weather fix, on by default** (sov87, PR #209): weather progresses and seasons follow story progress
  again: timed weather transitions no longer leave a permanent forced-weather lock, seasonal weather is looked up
  in the active season's day patterns, the day-0 pattern wraparound and the title's empty weather-reset stub are
  fixed, saves whose season fell behind the story catch up, and weather frozen by a finished script is released in
  free roam (never during missions). `LARP_WEATHER_FIX=0` turns it off. Retail build 1.0.2.1 only.
- **The F10 menu and the F9 panel in larp-dilih's own look** ("DILIH Heat"): see-through graphite panels with cut
  corners, the ember accent and the drop mark, text in Chakra Petch, Inter and JetBrains Mono (SIL OFL 1.1, in
  `bin\fonts`), drawn at the output's size so it is sharp at 1080p, 1440p and 4K. The menu has pages by topic
  (Display, Upscaling, Ray tracing, Detail, Frame generation, Controller, Performance overlay, About) instead of
  Picture / Untested; settings whose effect is not tested carry an UNTESTED mark, those taken at the next start a
  RESTART mark. Left / right step a value (A sets it, B cancels), Y (Delete) puts it back to its default, LB / RB
  change the page; the prompts show PlayStation's symbols with a PlayStation pad. About opens the log folder.
  settings.ini's keys and sections are unchanged.
- **Performance panel: position, size, layout, background** (F10, Performance overlay; settings.ini `perf_position`,
  `perf_size`, `perf_layout`, `perf_background`; position and size also on the launcher's Display page): any
  corner or the middle of the top or bottom edge, 75% to 200%, full or compact (frame rate and time alone),
  see-through or solid. Taken at once.
- **PlayStation 4 and 5 controllers work better:** a DualSense's adaptive triggers and light bar now work with the tester
  package (SDL3.dll beside larp.exe, which before kept them still), and the game's effects reach the right trigger
  (L2 effects went to R2) at the right strength: weapon resistance, the PlayStation version's R2 notch when driving,
  trigger rumble, and the light bar colours the game sets (police lights). New: the PlayStation version's rumble
  between the two motors, haptics on a DualSense connected by USB (off by default: `ds_haptics = on`), and a trigger
  strength (`ds_trigger_strength`: 100%, 75%, 50%, 25%). Triggers are released and rumble stops when the game loses
  focus and when it ends (a crash, Ctrl+C or the window closed too), so no trigger stays stiff. Rumble can be turned
  off (`pad_rumble = off`); an Xbox One or Series pad gets the game's trigger rumble on its trigger motors. The log
  names each controller at the start (SDL or XInput, and its type). Ported from larp-frontier RC1, which carries
  larp 1.2.0's PS5 controller work from lobomfz/VIctory-xmem#273 (CREDITS).
- **DualShock 4 first-class:** its light bar shows the game's colours too (magenta, police red and blue, amber) through
  SDL and larp's own reader (USB and Bluetooth); `ds_lightbar` fixes a colour or turns it off for either pad. A
  DualShock 4 keeps its own rumble (the PS5 split is the DualSense's alone) and is never sent trigger effects or
  haptics. Checked on a real DualShock 4 over Bluetooth, through SDL and through larp's own reader: rumble and the
  light bar colours. `larp pads --test` rumbles each pad and shows the light bar colours, for support.
- **Launcher, Controls page:** rows for Rumble, Adaptive triggers, Trigger strength, Haptics and Light bar, and a line
  naming the connected controllers (from `larp pads`), with a note when SDL3.dll is missing; with a DualShock 4 the
  DualSense-only rows are greyed out. The sidebar shows the controller in front ("DualSense", "DualShock 4", "Xbox" or
  "Keyboard"). The window is a little taller for the rows.
- **Controller page:** button prompts (`button_prompts`), DualSense adaptive triggers (`ds_triggers`) and lightbar
  (`ds_lightbar`) in settings.ini and F10, taken at the next start; `LARP_PROMPTS`, `LARP_DS_TRIGGERS` and
  `LARP_DS_LIGHTBAR` still win.
- The panels are laid over the picture by a small blend draw, recorded only while one shows; with none shown a
  present still reads one flag and nothing else.
- **Fixed on NVIDIA: blocky shadows and dark skin after a restart.** NVIDIA's driver numbers static samplers in
  the order they are first made, and a pipeline loaded from the disk cache in a later run kept the old numbers,
  so it sampled through the wrong samplers. The title's 25 samplers are now made first, in one fixed order
  (larpcity/larp #1858 by Oztürk Yunus). The pipeline cache is made again once on the first start.
- **Swap chain made again when the title destroys its window** (a white screen from then on before;
  DelusionFix 1.5.0, by way of CNF's larp source of 2026-12-07).
- From CNF's larp source of 2026-12-07 (GPL-3.0-or-later), **all off by default**, for A/B tests:
  `LARP_SEND_AS_PREPARED=1` (the title's lists of one submission go to the card in groups, each as soon as it is
  prepared, only where the groups are independent; `report` only counts; `LARP_SEND_AS_PREPARED_PARTS=2..8`,
  default 3; by MackarelGhost's cnf-extras), `LARP_SCOPED_COPY_BARRIER=1` (the waits around buffer copies on the
  card no longer drain render target and depth work) and `LARP_BARRIER_DEDUP=1` (a title barrier call's
  repeated global barriers recorded once; both DelusionFix 1.5.2), `LARP_TILE_ALLOC_PATCH=1` (32-lane cards: a
  console program's two-step tile-list allocation done per lane, so the two halves of a 64-lane wave no longer
  take each other's tiles; turning it on translates the affected programs again).
From larpcity/larp's open pull requests (GPL-3.0-or-later), ported by hand, each off unless its switch is on where
it changes speed or behaviour:
- **Variable rate shading** (`LARP_VRS=1`, off by default; larpcity/larp #2120 by scratchyone): the title's own
  shading rates and rate image go to cards with D3D12 VRS Tier 2 (the rate image is cut down to 16 x 16 tiles on
  NVIDIA, keeping the finest rate of each block). Less pixel work where the title asks for it; the picture is then the
  console's coarser shading there.
- **Fewer barrier calls** (`LARP_BATCH_TRANSITIONS=1`, off by default; larpcity/larp #2112 by scratchyone): the
  title's legacy texture transitions of one call go to the card in one `Barrier` call (a new one only where a texture
  is named again). Same barriers, fewer calls; the picture is unchanged.
- **Faster warm start** (`LARP_WARM_ROOT_SKIP=1`, off by default; larpcity/larp #1925 by MoonYueya, after #481 by
  ZerefDragnee1l): at a start after the first, a pipeline whose blob is already on disk is passed over before its root
  signature is made, not after (some 85,000 root signatures fewer at a warm start). Nothing else changes.
- **Start-up fix: the Agility SDK check no longer trusts a damaged DLL's header** (larpcity/larp #2133 by
  amazedturnip): a section whose end wraps past 4 GB is read as no match instead of an overflow.
- **Shader cache fix: a temporary file left by a crashed run no longer fails a translation** (larpcity/larp #2161
  by amazedturnip): the write steps over a stale `.tmp-*` name to the next one.
- **Wave32 translation fixes** (on by default, `LARP_W32_DST_READS=0` turns them off; larpcity/larp #2096 by egemego): on NVIDIA's
  32-lane waves, a value an accumulate (`v_fmac`/`v_mac`), swap or dot product makes from its own per-lane
  destination is no longer taken as the same in every lane, and DPP row write masks test the console lane, so the
  upper half of a split 64-lane wave uses its own rows. Changes the picture only where the old translation was
  wrong; the shader cache is translated again with it on.
- **Exact sign moves and rounding in translated shaders** (on by default, `LARP_ISA_EXACT=0` turns it off; larpcity/larp #2095
  by egemego): `abs`/`neg` on plain moves and selects keep denormals and NaN bits, and round-to-nearest conversions
  no longer round 0.49999997 up to 1. Changes the picture only where those values occur; the shader cache is
  translated again with it on.
- **8 GB cards: smaller texture heaps and a resident alias pool** (both off by default; larpcity/larp #2073 by
  RussianSanta12, after #1017 by Doffi4): `LARP_TEX_BLOCK_MB=auto` cuts streamed textures from 32 MB heaps instead of
  64 MB on a card whose budget is 8 GB or less (or `LARP_TEX_BLOCK_MB=<8..256>`), so heaps empty and go back to the
  card sooner; `LARP_ALIAS_RESIDENCY=high` gives the targets' alias pool the system's high residency priority.
- **8 GB cards: an automatic streaming budget** (`LARP_STREAM_AUTO=1`, off by default; larpcity/larp #1122 by skid
  with #2136's floor by 4ledmt): with no `--stream-budget` (options.ini `stream_budget = default`), a card with
  under 10 GB of its own memory streams within a third of it (of the process's budget there if smaller), at least
  1536 MB, instead of the console's budget.
- **Ray tracing: damaged streamed meshes cannot reach the structure builder** (`LARP_RT_SANITIZE=1`, off by default;
  larpcity/larp #2004 by egemego): a triangle whose block or vertex index lies past its mesh's becomes empty, and a
  vertex at NaN, infinity or past 1e10 makes its triangle inactive, instead of what may hang the card (a TDR).
- **D3D12 rule fixes in recorded lists** (larpcity/larp #2010 by egemego, in part): a copy of a texture onto itself
  (two of the title's resources on one host texture) is skipped, a depth clear that clears nothing is not sent, and
  query result ranges are bounds-checked without overflow.
- **A WM_CLOSE from another program ends the game cleanly** (larpcity/larp #2035 by egemego): `taskkill` without
  `/F` or a tool that closes the main window now suspends and ends the title as the close button does, instead of
  destroying the window while the title keeps presenting to it.
- **DLSS: the render size without the grid's padding** (`LARP_DLSS_CROP_PADDING=1`, off by default; larpcity/larp
  #2111 by scratchyone): where rounding the render size up to 16 pixels left lines past the output's aspect (as
  1920x1088 for 4K Performance), DLSS is given only the lines the title draws. At 1440p Quality nothing changes.
- **Readback race fix** (larpcity/larp #1774 by AntoanBG3): a GPU readback landing while the layer checked a title
  buffer for CPU writes could be taken as a CPU write and sent back up over the newly landed data; the check is now
  a proper sequence lock (the comparison only counts if no landing or upload ran meanwhile).
- **Freeze fix: the game no longer hangs for good when the house repairs task completes** (`LARP_TINT_FIX=1`, off by
  default until tested in the game; larpcity/larp #553 by dot-mike): the title's lookup of an object in the frame's
  instance map gives up at an empty slot instead of probing for ever for an object it no longer holds; that object
  draws nothing for that frame. Only a truly empty slot ends the lookup (a deleted mark does not).
- From DelusionFix v1.6.0 (DelusionalWizard/DelusionFix, GPL-3.0; README, "DelusionFix 1.6.0 ports"), **off by
  default**, for A/B tests: `LARP_BYPASS_GAME_TAA=1` (the title's TAA, left at default, is turned off while DLSS or
  FSR answers in place of the title's own upscaler), `LARP_EVEN_PACING=1` (after a late frame the next one begins
  a whole frame interval after it, not at once to catch up; from VIda-LARP by Zelbrad), `LARP_KEPT_MAX_MB=<MB>|auto`
  (a cap on the streamed textures kept for reuse after the title let them go; `auto` is DelusionFix's default, a
  24th of the card's memory target within 128-512 MB; unset, they are only trimmed to the card's budget as before).
- **`LARP_KEPT_SWEEP=1` (off by default): stale buffer slots let go of their video memory.** A view-heap slot the
  title never writes again after releasing its buffer kept that buffer alive for the run; with the switch on, such
  constant and buffer slots are made null once a second and the card gets the memory back (larpcity/larp PR #905
  by Lakanya, as TrinityForever15's larp-rdna2 carries it with its type-safety fix). Measured before the port:
  video memory in use creeps 6-11 MB a minute over 40-minute runs, levelling in steps, in 1.2 to 1.2.3 alike.
  present still reads one flag and nothing else. `LARP_OVERLAY=0` draws no panel at all (no F10 menu, F9 panel or
  pipelines' progress), should a card refuse the draw.
- **Performance panel: CPU, and F1 opens it.** A CPU row (the game's share of the whole processor and the whole
  system's, with a bar) in the full layout and the game's share in the compact one, read four times a second with
  the panel's refresh (nothing per frame). F1 shows and hides the panel, as F9 still does; neither key reaches the
  game (`LARP_FIRST_PERSON_KEY=F1` keeps F1 for first person).

- **Memory watch** (on by default, `LARP_MEM_WATCH=0` off): a thread looks at the card's memory, RAM, commit and the
  layer's pools once a minute; every 10 minutes an info line with the 30-minute slope and the three categories that
  grew most; a warning past `LARP_MEM_WATCH_WARN_MB_MIN` (20) MB/min over 30 minutes or a category +1 GB; at
  `LARP_MEM_TRIM_PCT` (90) of the card's budget the layer's budget is held at the use, so kept mip textures and empty
  texture heaps go; still over 95% after a trim, or the commit over 92%, a 15 s "Memory running low - save and restart
  soon" notice. A summary line at exit and in every crash report. Nothing is added to the frame.
- **DirectStorage: the oldest batch first, one worker woken per read** (on by default; zeex64's ReVIctory f49e421,
  as DropItLikeItsHot d0150b1d7 carries it): the title retires its batch ring in order and waits on the oldest batch,
  so within a priority the workers now start the oldest submitted batch first, and in a batch its costliest reads
  first, instead of sharing themselves fairly between the queues (which made every batch in flight finish late when
  the workers were all busy). The weighted round robin between priorities, the staging limit and the head-of-line
  bypass stay; status entries and first-failure reporting are unchanged. `LARP_DSTORAGE_ORDER=fair` goes back.
  `LARP_DSTORAGE_WAKE=one` (a submit wakes one idle worker per read instead of all) stays off: one run with it sat
  at the loading screen.

**Quality of life** (ported from other larp repositories, each credited):
- **Photo mode saves its photos.** Taking a photo used to fail with "couldn't save, please try again later"; the
  picture on screen is now saved as a full-size PNG (`photo_<date>_<time>.png`) in a `larp photos` folder in your
  Pictures folder (OneDrive's too); `LARP_PHOTO_DIR` names another folder. The game's own gallery does not list them
  (larpcity/larp #1010 by Geckomacabre).
- **First-person field of view** (F10 Display page, `first_person_fov`, `LARP_FIRST_PERSON_FOV`): 70 to 120
  degrees (at 16:9; wider screens see more at the sides), changed at once; aiming and sprinting still zoom as the game
  zooms. Default: the game's own. Game build 1.0.2.1 only (larpcity/larp #1871 by reqlay).
- **Exit Game in the pause menu** (F10 Display page, `exit_game`, `LARP_EXIT_GAME=1`; off by default, taken at
  the next start): Pause, Game shows the game's own Exit item; after its Quit Game warning the game closes to the
  desktop like the window's close button (saved pipeline cache and all) instead of loading the last save. Game build
  1.0.2.1 only (larpcity/larp #613 by muhammed-aksoy).
- **Mouse clicks no longer stick** when the button was let go outside the game's window (a notification or another
  window in front for a moment): a button the mouse itself has up is let go after 150 ms (larpcity/larp #1889 by
  Anon0ne). Keyboard and mouse without bindings.ini.
- **The mouse stays in the game's window** after a notification or another window takes the front, or the window
  moves: the captured cursor's clip is put back (larpcity/larp #1890 by Anon0ne).
- **No mouse cursor over the picture when playing with a controller only** (`LARP_CONTROLS=pad`); the title bar
  and borders keep theirs (larpcity/larp #1538 by vanya890).
- **Launcher: picking the game checks its folder.** When `shaders.rpf` is not beside the chosen .exe (a wrong file
  or a half-copied game) the launcher says so and asks before keeping it, instead of the game failing to start later
  (after hawttawtyprincess's launcher 1.0.6/1.0.7 setup checks).
- **Launcher: an Owned add-ons row to turn on DLC you own (store IDs)** (the Advanced page; `LARP_OWNED`, or
  settings.ini's `owned_addons`): store IDs of add-ons you own on your Xbox account, commas between (9PN4LLBR8RCH is
  the Ultimate Edition Upgrade); words that are not store IDs (12 letters and digits) are dropped with a note. The log
  lists every add-on the game asks about and which were granted (search `store:`), and the F10 About page shows them.
  `LARP_OWNED_DURABLES` and `VICTORY_OWNED_DURABLES` are taken too (Bad3r, from larp-linux 8c32f20).
- **Keyboard and mouse: the full default key layout (every situation: on foot, aiming, driving, flying,
  phone, menus...).** The owner's keymap is the default, whole, and the package ships it as `controls.ini`: each
  situation has its own keys ([foot], [aim], [vehicle], [aircraft], [tab_menu], [menu], [minigame] and more) and
  [general] works in all of them. larp tells on foot, aiming, driving, flying, the weapon wheel and menus apart
  (the phone, bicycles, swimming and parachutes not yet: those use the on-foot or driving keys); U switches to the
  minigame keys. Combinations like `Shift+WheelUp` work; `tap` and `long` on one key (Ctrl: crouch / rest) are told
  apart. An older `controls.ini` still works (its keys bind on foot, in general and in menus). The launcher's mouse
  rows now win over `controls.ini`'s sensitivity and invert.

From cuddlyblanket/larp-frontier (GPL-3.0-or-later), ported by hand, each off by default where it changes behaviour:
- `LARP_UPSCALER_SCALE` takes a mode's name too: `quality`, `balanced`, `performance`, `ultra_performance`, `dlaa`.
- **Short key taps no longer missed** (with `bindings.ini`): a key or mouse button pressed and let go between two of
  the title's frames stays pressed until the title reads the pad (at most 100 ms). On; `LARP_KEY_TAPS=0` turns it off.
  From gamingwithhomie's larp 1.1.8, by way of larp-frontier.
- **Hide the cursor on a controller** (`pad_hides_cursor` in settings.ini and on F10's Controller page,
  `LARP_PAD_HIDES_CURSOR=1`; off by default): in fullscreen the mouse cursor hides while a pad plays and comes back
  with the mouse, a mouse button or a key. From CNF's larp, by way of larp-frontier.
- **Button prompts that follow the input used last** (`button_prompts = last`, F10's Controller page, `LARP_PROMPTS=last`):
  key caps after the keyboard or mouse, the pad's pictures after a pad, in each menu or HUD part loaded after the
  switch. A held or drifting stick does not count as using the pad. The default (`auto`) is unchanged.
- **Monitor choice** (`monitor` in settings.ini and on F10's Display page, `LARP_MONITOR`): the game's window opens
  in the middle of the monitor named, by its number in Windows' order (or a device name such as `\\.\DISPLAY2`
  in the variable). Default `primary`: where Windows puts it, as before. Taken at the next start.
- **RTX 40: DLSS frame generation at 3x and 4x, built in** (`dlss_mfg_unlock`, F10's Frame generation page,
  `LARP_DLSSG_UNLOCK=1`; off by default): through Streamline or Skodar, NVIDIA's model and Streamline's maximum are
  changed in memory (never on disk), only where their bytes match; else 2x stays. Not done while the MFG Unlocker mod
  is loaded. From CNF's larp, after dashdogy/MFG-Unlocker (MIT).
- `LARP_DLSS_REUSE=1` (off by default): the DLSS feature of a context the game destroyed is kept and taken again by the
  next context that asks for the same, instead of a new one made (a 1.5 to 2 s hold at scene changes and cut-scenes).
- **A cap on the pictures shown and smooth frame pacing** (`frame_cap`, `frame_pacing` in settings.ini and on F10's
  Display page; `LARP_FRAME_CAP=auto|<30..360>`, `LARP_FRAME_PACING=smooth`; both off by default): `auto` caps just
  under the monitor's refresh so variable refresh stays in range, frame generation's pictures counted; smooth pacing
  holds the game's frames to the time they have lately taken, for an even rate at some cost in average frame rate.
- **HDR tone mapping before the HUD** (`hdr_tonemap` and its rows on F10's Display page, `LARP_HDR_TONEMAP`; off by
  default): hdr-larp's RenoDRT, ACES, DICE or Reinhard (or the game's curve with the grading) to the display's peak, in
  place of the game's final composite, under larp-dilih's HDR10 output; peak, scene white, black floor, contrast,
  saturation and more change live. Needs the `replace-hdr` shaders in the build.
- The game window's title bar follows Windows' dark or light theme (`LARP_DARK_TITLE=0` leaves it as before, `1` always
  dark). Darner's, by way of larp-frontier.
- A line at the start when the PC's memory runs below its rated speed (XMP or EXPO off in the firmware);
  `LARP_NO_ADVISOR=1` silences it.
- `larp zip-logs`: the newest logs, settings.ini, crash notes and the launcher's settings in one .zip for a bug report,
  the Windows user name taken out of every path.
- Key-cap prompts with Darner's `bindings.ini` name the keys it binds (F for Interact), not the stand-in pad's.
- Ray tracing: the positions pass reads an instance's transform once a thread instead of three times a triangle; the
  structures' map is read under a shared lock, and two buffer addresses are kept instead of asked for each frame.
  Same results; less card and processor time in the structure builds (CNF's larp, by way of larp-frontier).
- `LARP_RT_NARROW_BARRIERS=1` (off by default, for an A/B): the ray-tracing structure copies and instance arrays wait
  on the buffers they wrote alone, not on every unordered-access write before them.
- **Video memory limit (F10/launcher): keep larp under a share of your card, for OBS or a browser.** `vram_limit` = off or
  50% to 90% of the card's own memory (`LARP_CARD_BUDGET_PERCENT`), taken at once; Windows' budget, `--card-budget` and
  the memory watch still hold where lower, and the log says which one bounds.
- **8–12 GB cards: the texture cache is capped by default** (a 24th of the memory target, 128 to 512 MB), so kept
  texture detail no longer crowds out what the game streams. `kept_auto_cap = off` (`LARP_KEPT_AUTO_CAP=0`) turns it off;
  `kept_textures` (2 to 16 GB) or `LARP_KEPT_MAX_MB` sets a cap of your own. Larger cards are unchanged.


## 1.2.3 (2026-12-07)
**Against 1.2.2 on the same bench** (the bench house, continuous pans, 1440p DLSS Quality + Ray Reconstruction, RT on,
empty settings, RTX 5080; PERF-123-final vs PERF-REG-r122): **33.6 fps vs 28.8 (+17%)**, median frame 24.9 ms vs 30.1,
**frames over 50 ms 3.6 a minute vs 10.3 (-65%)**, p99 39.9 ms vs 47.4, worst 59 ms vs 71, card busy 22.9 ms vs 24.7.

- **Pink / white blobs guard:** no NaN or infinity reaches DLSS any more (jitter, motion-vector scale, pre-exposure,
  frame time); one bad value there spreads through the upscaler's history as pink or bright blobs (ZerefDragnee1l
  3c88d8940, 1fd05bbf0).
- **DualSense: adaptive triggers and the lightbar turn on by themselves** when a DualSense (or Edge) is connected
  at the start (the triggers carry the game's effects; the lightbar is the PlayStation version's magenta).
  `LARP_DS_TRIGGERS=0` / `LARP_DS_LIGHTBAR=off` turn them off; `LARP_DS_LIGHTBAR` takes any colour.
- **Audio crackle fixes** (player report: crackling with gunfire and a yelling crowd, and after a crash's slow motion
  until a restart): the XMA decoder no longer writes about 1 KiB past the title's small overlap buffers into the
  title's own audio memory at every seam between a voice's buffers (only a 16-byte marker now; larpcity 29ba7abf8);
  its writes to the context words the title also writes are atomic, so a title's "input valid" can no longer be
  undone; and Opus voices decode on the title's audio thread without a 46 KB allocation per packet or a new decoder
  per voice (the process heap's lock and fragmentation stalled the mixer). The "audio, last minute" line now also
  gives the time spent on the title's audio threads (Opus packets, reverb blocks).
- **Blocky (8 x 4 / 16 x 16) and jagged shadows fixed** (community patch; larpcity/larp's exact wave32 rules):
  the deferred lighting pass and the ray-traced lamp-shadow trace pass are translated exactly, and the lamp-shadow
  replacement shaders no longer race on their tile word. Soft shadows High and lamp shadows Low now draw clean.
- **New ray-tracing defaults** (faster, same picture): lamp shadows Low (the game's own), ray-tracing structures Low,
  soft shadows Low, sun shadows Medium. In our bench: 32.8 fps and 3.2 long frames a minute against 28.8 and 10.3
  for 1.2.2. Any of them can still be raised in F10 or the launcher.
- **Ray-traced sun shadows run at Medium at least**, whatever `settings.ini`, the F10 menu or the launcher ask
  (their Low gave blocky tiles). `LARP_RT_SUN_FLOOR` is gone.
- **Launcher: Ray Reconstruction is a row of its own** under the Upscaler (Off / On, with NVIDIA DLSS), with an
  **RR model** row (Default, D, E, F: NVIDIA's Ray Reconstruction models, `LARP_DLSS_RR_PRESET`). The render size
  is the Upscaler quality row's. A `dlss-rr` chosen before (launcher or F10) shows as DLSS with Ray Reconstruction on.
- **Skodar frame generator** (by Skodar, after Darner's Streamline driver): DLSS frame generation through NVIDIA
  Streamline, whose own swap chain shows and paces the frames, with Streamline's Reflex. Chosen with Frame generator:
  Skodar in the launcher (or `frame_generator = skodar`, `LARP_FRAME_GENERATOR=skodar`). The package now ships
  NVIDIA's Streamline 2.14.16 files (bin\streamline, signed by NVIDIA; licences in licenses\streamline).
  **Skodar is the Automatic frame generator on RTX 40/50 cards** (its picture is clean where the layer's own DLSS
  frame generation tore edges); other cards keep DLSS or FSR. `LARP_SKODAR_AUTO=0` keeps the layer's own.
  Skodar's second build: DLSS frame generation now gets the game's real camera (its matrices and how it moved) and the
  picture without the interface, and resets on the first frame with a camera: fewer torn edges while the camera moves.
From larpcity/larp (the main larp project, GPL-3.0-or-later), its fixes after gamingwithhomie's v1.2.0:
- **Shadows, reflections and lighting on 32-lane cards (NVIDIA):** nine of the game's compute programs (shadow
  masks incl. the ray-traced one, the deferred fallback and probe gather passes, the voxel resolve, the
  intensity-based light clustering) now translate exactly instead of half a wave at a time, which drew coarse
  squares in reflections and lighting; the irradiance cache's shading pass translates cleanly too
  (aptenstudio 3782be1c2). The shader cache is translated again once on the first start.
- Quad mask variants (dithered clouds and fades) stay made once made, so they no longer flicker drawn whole
  after the start (hederbrian d241fd198, #1640).
- Controllers: a trigger effect on one trigger leaves the other trigger's rumble alone (smacket 658645a97, #1617).
- `LARP_D3D12_DEBUG=0` / `LARP_D3D12_GBV=0` now mean off (before, any value turned them on) (Pavan Rikhi 1e2ebf448, #774).
- Performance: GPU write-watch and slot-free scans (eyyun 56e8ad001, 419f724ad), pager block reuse (vanya890
  c8cbcec70), 3D texture tiling (Zeref e108d2478), DirectStorage staging fairness and workers capped by installed
  RAM (Zeref a9a94f505), input statistics only gathered with debug logging (ExzoTikStyle ff772f36e, 297d8852c),
  opt-in worker wait polling (vanya890 bc426bfc8); `LARP_CARD_TIMES` times the FSR upscale and logs the copy
  queue (P2xe1 0b83a2186, 4e27c791e).
- **Blocky lighting and lamp shadows on 32-lane cards (NVIDIA):** the deferred lighting pass and the 64-lane
  ray-traced local shadows trace pass translate as whole console waves, which left flat 8 x 4-pixel blocks in the
  lit picture and in lamp shadows (RT local shadows above Low). `LARP_SHADER_SAVE_ONLY=<hash>,...` limits
  `LARP_SHADER_SAVE` to those shaders (community patch via nullpaste.org/rAgI_uV_eEkj). The shader cache is
  translated again for those two programs.
- **Small buffer copies from standing heaps, on by default** (cnf-extras `LARP_COPY_SLABS` + `LARP_ONE_MAKER`, with
  our slab fix: stock kept ahead of bursts, one thread makes each new copy): on the retest at the 1.2.3 defaults
  34.7 fps and 7.4 long frames a minute against 32.7 and 13.8 without (two runs each, memory level). `=0` turns
  either off.
- From the cnf-extras public package (GPL-3.0-or-later), **the rest off by default** (each `=1` to try, `report` to
  count only): `LARP_HEAP_AHEAD` (the 128 MiB heaps larp places small buffers in made ahead on a worker thread
  instead of mid-frame; smoother on the 1.2.3 retest, but its memory grew 100-120 MB a minute), `LARP_CARD_WAIT` (card waits timed in 1 s slices, a removed card ends the run with a report),
  `LARP_FEED_ON_STALL` (keeps the game's 30 s watchdog fed while one of larp's own waits is open),
  `LARP_VIEW_FINISH_GUARD` (a bound on a game lookup that can spin forever) and `LARP_RECSET_GUARD` (a guard
  on the game's 16-bit record-set overflow, from DILIH).
- **Fewer long frames: the title's render and recording threads run at its job threads' priority**, Windows' wake-up
  priority boost stays on and title threads flush denormal floats (GIMZZY's `LARP_RECORD_SIDE=1` priority part,
  `LARP_PRIORITY_BOOST=keep`, `LARP_DENORMALS=flush`, now on by default). Two 5-minute pans each: frames over 50 ms
  20.6 and 15.5 a minute before, 0.4 and 2.6 after; worst frame 222/131 ms before, 51/56 ms after. `=0` turns each off.
- **Also on by default now** (owner: "set all our winners as default"; one 5-minute pan each, `0`/`off` turns each
  off): `LARP_BUFFER_AHEAD` (cnf-extras; buffer copies made ahead of the draw: 6.0 long frames a minute and p99 41.2 ms
  against 13.8 and 43.1 without, memory level) and GIMZZY's `LARP_WC_KEEP` (the title's write-combined heap keeps a
  freed allocation's pages, up to 64 MB) with `LARP_MEMORY_SAVER` (idle copies in the PC's memory let go after 5 s
  instead of 10): 33.0 fps and 4.2 long frames a minute against 31.4 and 15.5-20.6.
- **CPU, memory and audio switches ported from GIMZZY's larp fork v3.0.0** (README, "Threads and memory"); besides
  the thread set above, each off unless set: `LARP_RECORD_SIDE_PARTS=reserve` (cores kept for the render side on
  hybrid CPUs), `LARP_BULK_CORES` (pipeline and storage workers on E-cores), `LARP_FIRST_DRAW`
  (pipelines created in play made at once), `LARP_HEAPL_KEEP` (the title's small-block heap keeps its pages),
  `LARP_AUDIO_DEVICE_MS`,
  `LARP_NVPROFILE=report|0`.
- **Ported from GIMZZY's larp fork v3.0.0 (dev switches, all off by default):** `LARP_RT_STRUCT_CACHE` (reuse
  ray-tracing structures the game loads again with the same inputs instead of rebuilding them on the card),
  `LARP_SLFG_CAMERA` / `_DILATED` / `_JITTERED` (frame generation motion flags), `LARP_INTERP_HIGH_HALF` (16-bit interpolation into the right
  register half: smoke and fire drawn as solid rectangles), `LARP_F16_NATIVE` (shorter, bit-identical 16-bit float
  narrowing in translated shaders), `LARP_CARD_RESERVE_MB`. See README, "GIMZZY ports".

## 1.2.2 (2026-12-06)
- **Fixed: the game hung for several seconds about once a minute (1.2, 1.2.1).** Two once-a-minute jobs added
  in 1.2 are now off by default: the "memory, last minute" log line (it walked the game's whole address space
  while holding locks; `LARP_MEMORY_LINE=1` turns it back on) and the driver shader cache re-trim under memory
  pressure (the driver then paged its cache back in; `LARP_DRIVER_CACHE_PRESSURE_MB=3072` restores it). The
  memory leak fix itself (1.2) is unchanged. The driver shader cache is again looked for during the first 5
  minutes only, as in 1.1 (each look walked the whole address space; in 1.2 it ran every minute all session).
- **Launcher:** Further switches take several switches on one line, separated by spaces (in 1.2 `LARP_A=0 LARP_B=0`
  on one line was read as one switch with the value `0 LARP_B=0`). One per line still works.
- **AMD Radeon:** compute programs that RDNA cards refused at 64-lane waves (and larp dropped) now translate,
  retrying without early-outs, then in the 32-lane form tested on NVIDIA; the replacement shaders are compiled
  pinned to 32-lane waves, the width they were tested at (PR #200 by c0ldpiston, with iceboerg00/larp-amd
  750aabb by larp-amd-fix). No change on NVIDIA, but the shader cache is translated again once on the first start.
- **Building from source:** `scripts\get-runtime.ps1` downloads the D3D12 Agility SDK, SDL3, FSR and (with `-Dlss`)
  DLSS into the build folder, each checked by Microsoft's/AMD's/NVIDIA's signature or a pinned SHA-256
  (PR #198 by c0ldpiston; SDL3 pin and `-NoFsr` / `-Dlss` added).
- `LARP_RT_SUN_FLOOR=0` (testing only) lets ray-traced sun shadows go below Medium; a 1.2.2 test run showed their
  Low brings back the blocky tiles, so the Medium floor stays.
- **Launcher: a Ray tracing row** (Auto, Ultra, High, Medium, Low) that sets the game's ray-traced shadow and
  structure settings together; Low lowers lamp shadows and structures and turns distant-light shadows off, the
  sun's shadows stay Medium. A mix set in F10 shows as Custom and is left alone.
- **Launcher: a choice in the Advanced window now stays** (MVFG went back to AMD FSR after closing it; HUD placement
  and scale too).

### HDR (`LARP_HDR=1`)
- With a custom resolution HDR10 never turned on (black start screen, then a washed-out picture): the HDR10
  scene plane is now the base and the HUD plane is laid over it (gamingwithhomie 0271a2a76 by Mathi5).
- HUD edges and shadows over HDR were too bright (premultiplied alpha); frame generation (DLSS-G, FSR, MVFG)
  took the HDR10 picture for SDR (ZerefDragnee1l 2e9e9fd87).
- The F10/F3 panels showed white at 10,000 nits; now at paper white. HDR is found on a second monitor or a
  monitor on the CPU's graphics; the swap chain carries HDR10 metadata at the display's peak (from Darner).
- `LARP_HDR=1 ` (a space after it, as cmd's `set LARP_HDR=1 && ...` leaves) turns HDR on (gamingwithhomie 39f2d1ae7, #982).

## 1.2.1 (2026-12-06)
- **Launcher: 3840x2160 in the resolution list.** In 1.2 the launcher had no 4K choice: a 4K value in its
  settings fell back to 2560x1440, and its resolution overrides the F10 menu, so 4K players got 1440p upscaled.

## 1.2 (2026-12-06)

### Fixed
- **Audio crackle and stutter after 30-40 minutes of play.** larp kept a table entry for almost every texture
  view the game made (the game leaves unused padding in its view descriptions, and larp counted each as a new
  "shape"). After half an hour the table filled RAM, Windows started paging, and frames and audio stalled.
  Now memory stays flat for a whole session (45-minute test: 22.3 GB the whole way, 8.6 GB of RAM still free,
  no stall burst; before: RAM down to 0.7 GB and hundreds of long frames between minutes 30 and 40).
  `LARP_PLACED_PADDING=0` restores the old behaviour.
- **NVIDIA's driver shader cache** is now trimmed for the whole session, not just the first 5 minutes, and
  handed back to Windows first when RAM runs low (`LARP_DRIVER_CACHE_PRESSURE_MB`, default 3072).
- **Audio clicks** where streamed sound crosses from one buffer to the next (`LARP_XMA_CARRY`, on).
- **Phone call voices** (gamingwithhomie 1250552dd): both voices present, at normal pitch.
- **Blocky 16 x 16 shadow tiles:** soft shadows now default to Low (the blocks come from the soft-shadow pass
  above Low). A soft-shadow value you choose yourself is kept.
- **Keyboard and mouse taken away by a drifting stick:** a stick now has to be pushed past half way.
- **GPU device-removed fixes** from other larp forks: a late read of a freed texture heap, queued uploads
  written into released space, a range allocator race that could hang the game, an AMD 64-bit compare, and
  oversized indirect dispatches.
- **Launcher:** the shader-heap step is asked once (cancelling the admin prompt no longer asks at every Play)
  and no longer freezes the window.
- Three harmless warnings that were in every player's log are now quiet.

### New
- **Native mouse look:** the mouse turns the camera directly (1:1, no stick acceleration or dead zone) when
  you play with keyboard and mouse. Cars: the camera stays where you put it and re-centres after 1.5 s.
  Launcher rows for mouse look, sensitivity, invert Y and the vehicle camera. `LARP_MOUSE_MODE=stick` brings
  back the old stick emulation.
- **Keyboard and mouse:** every mouse button can be bound, a melee alias, one-key Focus, keyboard key-cap
  button prompts (`LARP_PROMPTS=keys`), the default keys are a full keymap (tap / long / held / toggle), and the
  log names the controls.ini paths it searched when none is found.
- **Frame generation 3x / 4x on RTX 50 cards**, through NVIDIA's own driver path (no Streamline needed);
  Streamline is opt-in (`LARP_FG_BACKEND=streamline`). The HUD is no longer doubled by frame generation.
  Also: MVFG (motion-vector frame generation for any card), DittoSR, and DLAA (100% render scale).
- **MFG Unlocker and mods loader** (gamingwithhomie): loads an MFG Unlocker or mods you put in the folder;
  works with GIMZZY's layout and Kerosene's larp zip. Launcher row.
- **Ultrawide:** native 2560x1080, 3440x1440, 5120x1440 or your monitor's size; black bars for 16:9 on wide
  screens; HUD placement and scale (live in F10); the F10 menu keeps its shape.
- **First-person view** (F7, F10 menu, launcher row).
- **Intro:** play or skip the publisher's intro (launcher row), or skip every movie (`LARP_SKIP_BINK`).
- **Picture switches** (all off by default, launcher rows): screen gradient, screen overlay, depth of field
  (from Darner PR #483) and lens flare.
- **Audio:** volume boost or cut (`LARP_AUDIO_GAIN`, 0.25-4) and reverb off (`LARP_AUDIO_REVERB=0`).
- **Faster texture streaming on CPUs with AVX2:** compressed-texture decoding about 1.6x faster
  (`LARP_BCPACK_SCALAR=1` uses the old path).
- **NVIDIA CPU-visible VRAM** (`LARP_CVV=1`, opt-in, launcher row) for cards with a large BAR.
- **Launcher rebuilt:** Play and the everyday settings on one page, the rest under Advanced; settings it
  shares with F10 (upscaler, quality, sharpening, frame generation, frame rate, texture detail, first person,
  HUD) are the same values in both; HDR, exposure, button prompts rows; an **Open logs folder** button.
- Borderless window at start (`LARP_DISPLAY_MODE=borderless`); Z-ROX controller hold for mod menus
  (`LARP_TRAINER=1`); the pipeline bar says when it is loading cached pipelines rather than compiling.
- A once-a-minute **memory** line and **audio** line in the log, so long-session problems can be traced.
- **CPU-side experiments, off by default:** `LARP_COPY_SCATTER=2` sends thousands of small per-frame copies as a
  few GPU passes (halves that CPU work, about 3 -> 1.5 ms a frame, but frames are not faster yet: the card
  waits about 1 ms longer); `LARP_SUBMIT_SPLIT`; `LARP_SUBMIT_TIMES=1` for measuring. See README.

### Changed
- The tiled cascade-shadow pass runs larp's own translation instead of a hand-written replacement shader
  on every card (costs about 0.3 ms; `LARP_NVIDIA_SHADOW_REPLACE=1` brings the replacement back).

### Known issues
- Soft shadows above Low still show blocky tiles that grow over a session (see ISSUES.md).
- A main character's hair can look bleached in some light; not reproduced in testing yet.
- Speed is about the same as 1.1 (about 31 fps on the test bench: 1440p, DLSS Quality + Ray Reconstruction,
  ray tracing on, RTX 5080).
- GeForce GTX 10 cards still lack a mesh-shader fallback (most of the world does not draw); next release.

Thanks to the larp community authors credited in CREDITS.md: gamingwithhomie, iws322112, yyc160, susu, feng,
Kassadd, compl3xity1337, j, SheppardX / Christopher Helmbold, niiniiniintje, greedtv92, Zettrox, theforgotten669,
fuzeofficial, and the DropItLikeItsHot (DILIH) and Darner authors.

## 1.1 (2026-12-06)
- Mouse and keyboard came back after a controller was used (last device wins).
- PlayStation controllers (SDL3.dll in the package).
- The launcher sets the NVIDIA shader heap at the first Play (one admin prompt).

## 1.0 (2026-12-06)
- First larp-dilih release: CNF's larp with DILIH's work and community fixes.
