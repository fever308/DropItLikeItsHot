# Credits

This branch (`larp-base`) is **larp** by CNF, imported on 2026-12-05 from the
source archive the owner provided (`src.zip`); updated the same day from a newer archive (SHA-256 `936c4c11afc04b820ba17ac63f12114678adad36cccf2d78339cf5ce776a193b`).
larp is GPL-3.0-or-later (`LICENSE`) and is based on VIctory by Marvisak and its contributors (GPL-3.0).
Changes made at import: the `xtask` policy check and hook, `LARP_SHADERS_DIR` in `apps/larp/build.rs`, this file. Later changes are the commits on top.

Not in the repository: `shaders/replace/*.hlsl|.views|.interface|.hlsli` are larp's translations
of the title's own shader programs, which `docs/asset-policy.md` keeps out. The build reads
them from `LARP_SHADERS_DIR` (on the owner's PC: `C:/path/to/larp-shaders`).

The opt-in native high-rate presentation queue draws on the approaches of janvitos and
nikitronick-crypto (larpcity/larp #1232 and #4297), and the deadline adjustment by owsware
and RussianSanta12 (#2577), under the larp project's GPL-3.0-or-later licence.

Third-party code shipped by larp:
- D3D12 Memory Allocator (AMD, MIT): `crates/larp-gpu/d3d12ma/` (`LICENSE.txt`, `NOTICES.txt`).
- NVIDIA Image Scaling (NVIDIA, MIT): `crates/larp-gpu/src/nis/NIS_Scaler.h`.
- AMD FidelityFX CAS 1.20190610 (AMD, MIT): `crates/larp-gpu/src/cas/ffx_a.h`, `ffx_cas.h` (`cas/LICENSE.txt`),
  from GPUOpen-Effects/FidelityFX-CAS, unchanged but for `ffx_a.h`'s CPU-only half float tables, cut out (marked there).
- `xtask/` (asset-policy check, git hook) is ours, from DropItLikeItsHot.
- fontdue 0.9.5 (MIT OR Apache-2.0 OR Zlib) with ttf-parser, core_maths and libm (MIT), compiled into larp.exe for
  the overlay's text; the fonts the package ships in `bin\fonts` (Chakra Petch, Inter, JetBrains Mono: SIL OFL 1.1).
  Their licence texts and sources: `package/bin/licenses/fontdue`, `package/bin/licenses/fonts`, `SOURCES.txt`.
- libdeflate (Eric Biggers, MIT) through the crates libdeflate-sys and libdeflater 1.27.0 (Apache-2.0), compiled
  into larp.exe for `LARP_INFLATE=fast`. Licence texts: `package/bin/licenses/libdeflate`, `SOURCES.txt`.
- `package/configure.cmd`, `series-x.cmd`, `series-s.cmd`, `bin/launch.ps1` were CNF's, verbatim from larp's release
  package, and `bin/configure.ps1` CNF's with the NVIDIA shader heap added in 1.3; the tester package shipped them up
  to 1.3.3 and dropped them in 1.4 (the launcher does what they did).
- `launcher/` and `scripts/build-launcher.ps1` (the larp launcher) are ours, from DropItLikeItsHot's DILIH launcher
  (`launcher/Launcher.cs`, `scripts/build-launcher.ps1`): its theme, controls, options rows and `launcher.ini` taken
  over, its settings remade for larp's `LARP_*` variables.
- Ray-tracing position fetch (`LARP_RT_POSITION_FETCH`: `crates/larp-gpu/src/posfetch.rs`,
  `xtask posfetch610`) is ported from DropItLikeItsHot's prototype (branch `feat/rt-position-fetch`,
  commit 42d3b0ad9, `dilih-gpu` `hwrt/posfetch.rs`). The preview runtime and compiler it uses (Agility SDK
  1.722.0-preview, DXC 1.10.2605.37-preview, Microsoft) are fetched locally, not committed.
- DLSS Ray Reconstruction (`LARP_UPSCALER=dlss-rr`: `crates/larp-gpu/src/gbuffer.rs`, `rrdecode.rs`, the RR path of
  `dlss.rs`) is ours, ported from DropItLikeItsHot (`dilih-gpu` `streamline/rr.rs`, `streamline/rr_decode.rs`; the
  denoiser hashes in `README.md` from its `rrdenoise.rs`), moved from Streamline to direct NGX. NGX feature and
  parameter names are from NVIDIA's public DLSS SDK headers (`nvsdk_ngx_defs_dlssd.h`,
  `nvsdk_ngx_helpers_dlssd_d3d.h`); nothing of NVIDIA's is in the repository.
- `LARP_RT_FAST_TRACE` (`crates/larp-gpu/src/rt.rs`, `fast_trace_flags`) is ours, after DropItLikeItsHot's
  `DILIH_HW_RT_FAST_TRACE` (`dilih-gpu` `hwrt.rs`, branch `integrate/all-on`).
- `LARP_NO_VIGNETTE` (`crates/larp-shader/src/emit/by_hash/no_vignette.rs`, its switch in `by_hash.rs` and the
  launcher's Vignette row) is ours, made for larp-dilih.
- `crates/larp-shader/src/emit/postfx.rs` (`LARP_NO_VIGNETTE`'s radial guard, `LARP_NO_SCREEN_GRADIENT`,
  `LARP_NO_SCREEN_OVERLAY`, `LARP_NO_DOF`) is ported from Darner (TrustNo1/Darner, GPL-3.0) PR #483 by
  theforgotten669, `darner-shader` `emit/postfx.rs`, itself ported from VIda (`victory-shader`'s `emit`); the
  screen gradient after the idea of ZiZc3's VI-Patch "No Dark Edges" (github.com/ZiZc3/VI-Patch; no code or bytes
  of it are here). The PR's executable patches (`vi_patch.rs`: no aim vignette, no lens flare) are not ported:
  they are VI-Patch's, which has no licence. The launcher rows are ours.
- `LARP_NO_LENS_FLARE` (`crates/larp-shader/src/emit/by_hash/no_lens_flare.rs`, its switch in `by_hash.rs` and the
  launcher's Lens flare row) is ours, made for larp-dilih from the title's own programs; no VI-Patch or Darner code
  or bytes.
- `LARP_SHARPEN_MODE=cas` (the CAS path of `crates/larp-gpu/src/sharpen.rs`), `LARP_LUMASHARPEN` and `LARP_VIBRANCE`
  (`crates/larp-gpu/src/postfx.rs`) and their launcher rows are ours, made for larp-dilih; luma sharpening and
  vibrance are written from the published algorithms, with no ReShade or SweetFX source.

- `LARP_FILLED_LEVELS` (`crates/larp-gpu/src/texevents.rs`: `filled_on` and what follows it, `find`) and
  `LARP_CULL_FIRST` (`crates/larp-gpu/src/cullfirst.rs`, its program-name reader and chain names as they were)
  are ours, ported from DropItLikeItsHot (commit 827990626 `DILIH_FILLED_LEVELS`/`DILIH_FILLED_WATCH`, `dilih-gpu`
  `filled.rs`; commit d9bfc1cf9 `DILIH_CULL_FIRST`, `dilih-gpu` `cullwatch.rs` and `pipeline/make.rs`
  `program_name`), fitted to larp's texture registry and pipeline waits.

- The Atlas (`LARP_CHUNKS_ATLAS`: `crates/larp-gpu/src/pipeline/chunks/atlas.rs`, the budget fix in
  `pipeline/chunks.rs` and `pipeline/make/chunked.rs`, the test tool `pipeline/keydump.rs`) and the Atlas mid-layer
  (`LARP_TEX_LINKS`, `LARP_MIDLAYER_BUDGET`, `LARP_VRAM_LINE`: `crates/larp-gpu/src/place.rs`, `texlinks.rs`,
  `texplaces.rs` as given, the hooks in `mips.rs`, `hostmem.rs`, `host/meter.rs` and `pipeline/chunks.rs` fitted to
  our store and chunks): from the Atlas package (`atlas-src`, 2026-12-08) and its mid-layer package (2026-12-08,
  patch against larp-dilih 1.2.4.2), given by the owner. The packages name no author, and the Atlas's README says
  "License: not chosen yet"; the mid-layer states none. The offline tools that build the tables (Python and C#,
  over Leonida's `world_index.py` / `shader_carve.py`, GPL-3.0-or-later, and rpf9-explorer's Core, which states no
  licence of its own; its third-party notices are MIT) are not in the repository, nor are the tables (made from each player's own copy of the game) or the
  packages' viewers. The packages' map viewers load the gtadb.org community map tiles (CC BY 4.0).

- Includes Atlas Package (Atlas, Mid-Layer, Loom) — GPL-3.0-or-later. Its release of 2026-12-10 ("Atlas Package
  Contributors"; its CREDITS name no handles), given by the owner for 1.3 RC5, ported by intent onto 1.3, each part
  behind its own switch (since RC4 on by default but `LARP_COMPUTE_CHAIN` alone and `LARP_BARRIER_COALESCE`): the mid-layer budget v2 (`LARP_MIDLAYER_BUDGET=atlas`,
  `crates/larp-gpu/src/texplaces/v2.rs`, `texatlas.rs`, the order's copy, ticks and the growth hook in `mips.rs`, the
  cell's lock-free read left out), the headroom cap (`LARP_MIDLAYER_CAP`, `mips.rs` `midlayer_kept_cap` and its test,
  theirs), the quiet driver cache trims (`LARP_DRIVER_CACHE_QUIET`, `drivercache.rs`, written from their update note
  C07: the code was not in the release), Loom (`LARP_COMPUTE_CHAIN`, `LARP_COMPUTE_CHAIN_TEX`,
  `LARP_BARRIER_COALESCE`, `LARP_SYNC_AFTER_COMPUTE`: `crates/larp-gpu/src/barriers/loom.rs`, their narrowing rules,
  buffer and tests, with the chain's start taken per entry and the graphics wait owed also for entries naming any
  access; the hooks in `list.rs`, `host.rs` and `barriers.rs` ours) and the scoped ray-tracing build barriers
  (`LARP_RT_ENHANCED_BARRIERS`, their C44, in `rt.rs`). The package lists as its references larp (CNF), VIctory
  (Marvisak), DropItLikeItsHot, Darner (cafe), vodka (skuza-oss), bandaid (dsvk) and Leonida (ItsNotRexed). Not
  ported: its tools (Python, C#), launcher and tables (the tables, made from a player's own copy of the game, stay
  outside the repository and are built into larp.exe from `LARP_ATLAS_DIR`).

- From Atlas v1.9 (ciips/ATLAS, 13d4c4c, GPL-3.0-or-later; the same Atlas Package as above, its section 7(b)
  notice kept), ported by meaning onto 1.3 for 1.3.3, each behind its own switch, on by default since 1.3.3
  (`docs/SWITCHES.md`, "Atlas v1.9 ports"):
  - `LARP_UPLOAD_POOL` (its C54, v1.6 95d8677, and C60, v1.9 13d4c4c): `crates/larp-gpu/src/host/uploadpool.rs`
    (classes, caps and idle trim as theirs, per-class locks), the shared arenas in `texevents.rs`, `pieces.rs` and
    `mips.rs`, the list uploads and the once-per-drain retirements in `host.rs`; their move of oversized list
    scratch into the pool (system memory) is left out.
  - `LARP_INDIRECT_SPLIT` (its C53 "smart split", v1.5 6bb8a64): the programs' screen kinds and part counts in
    `crates/larp-gpu/src/indirect.rs`, keyed on the title's render and output size (`dlss.rs`) instead of the swap
    chain's, and with the clamp kept on every dispatch (their elision of the clamp is left out).
  - `LARP_COPYAHEAD_RW` (part of its C55, v1.6 95d8677): the read-lock look and the pruning of dead notes in
    `crates/larp-gpu/src/bufahead.rs`; their rule that skips a range while its copy is alive is left out.

- From Atlas v2.2 and later Loom pieces (ciips/ATLAS, git.gtahub.st/ciips/ATLAS, GPL-3.0-or-later; the same Atlas
  Package, its section 7(b) notice kept), ported by meaning onto 1.4 by WhoTookCiips (branch `1.4-atlas`) and
  merged onto dilih-stable 1.4.1, each behind its own switch (`docs/SWITCHES.md`, "ATLAS ports"):
  - `LARP_RT_PARALLEL_BUILDS` (its C50A, C65A, C66 and C67A; `LARP_RT_PARALLEL_BLAS` there): the held barrier
    after builds and the ranges' check in `crates/larp-gpu/src/barriers/rtpar.rs`, its hooks in
    `barriers/loom.rs` and `list.rs` `with_recording`, and the call's choice and ranges in `rt.rs`; rebuilt on
    1.4's `LARP_RT_ENHANCED_BARRIERS`, the held barrier with 1.4.1's `LARP_RT_POST_BUILD_SYNC` syncs. Their parallel
    compaction copies (C67A) and their removed barrier on the
    counts and pool (C65A) are left out.
  - `LARP_SCOPED_DIFFERS_BARRIER` (its Loom C69B): `crates/larp-gpu/src/host/scopedbarrier.rs` and its hook in `host.rs`.
  - `LARP_RECORD_PACK` (its C48, after VIKit d50d6df8): `crates/larp-gpu/src/draw/iacache.rs`, its hooks in `draw.rs`
    and the read path in `descriptor/stage.rs`.
  - `LARP_VRS_CACHE` (its Loom C57): `crates/larp-gpu/src/vrs.rs`, the write count in `resource.rs` and its hooks in
    `host.rs` and `draw.rs`.
  - `LARP_COPY_BATCH_BARRIERS` (its Loom C56): `crates/larp-gpu/src/barriers/copybatch.rs`, its hold in
    `barriers/loom.rs` and its hooks in `barriers.rs` `wait`.
  - `LARP_SKIP_EMPTY_WORK` (its Loom C52, the occlusion line left out): `crates/larp-gpu/src/draw/emptywork.rs` and
    its hooks in `draw.rs`.
  - `LARP_RETIRE_BUCKETS` (its C11, after Darner #274): `crates/larp-gpu/src/host/retirebuckets.rs` and its hooks in
    `host.rs` (`retire`, `retire_release`, `bury`, the objects line).
  - `LARP_SHADER_D2` (its C47, C64 and C65B, after VIKit by jaylikesbunda, GPL-3.0):
    `crates/larp-shader/src/emit/bitcode/d2.rs` and its hooks in `bitcode/opt.rs` and `emit/shader.rs`;
    two fixes on the port (a sync-only group barrier, a heap index's first-lane read); run after 1.4.1's vodka
    passes, its `pass_guard_in_heap_shifts` not wired.
  - `LARP_DEEP_BARRIERS` (its C46, after VIKit d50d6df8 by jaylikesbunda, GPL-3.0, and its C51A/C51B):
    `crates/larp-gpu/src/barriers/deep.rs`, its hooks in `barriers/loom.rs` (the buffer's push and record, the
    narrowing before a dispatch) and in `barriers.rs` `title_groups`; its C51C (the clamp's wait) has no
    counterpart in 1.4.
  - `LARP_ROOT_SIG_DEDUP` (its C59A and C59C): `crates/larp-gpu/src/pipeline/rootsigs.rs`, its use in
    `pipeline/host.rs` and the heaps' set in `draw.rs`; its C59B is 1.4's `LARP_DRAW_DEDUP` already.
  - `LARP_ENTRY_CACHE` (its C61): `crates/larp-gpu/src/draw/entrycache.rs` and its use in `draw.rs`'s walk
    of a table's list; an entry with a slot of the list's own before is walked as before.
  - `LARP_WDDM_BATCH` (its C63): `crates/larp-gpu/src/host/preludes.rs` and its use in `host.rs`
    `texture_send`; narrowed to the mip handles' copies and the texture events' uploads, sent in one call at the
    end of the drain (their batching of the title objects' uploads and the prepend onto the title's submission
    are left out).
  - `LARP_CARD_COMPARE_RUNS` (its Loom C69, from larpcity/larp PR #3392): `crates/larp-gpu/src/host/cardruns.rs` and
    its use in `host.rs`. C69's descriptor slot bit sets (after larpcity/larp PR #888) are left out: they are not
    behind a switch.
  - `LARP_NARROW_INDIRECT`, `LARP_CLAMP_WAIT_NARROW`, `LARP_SYNC_AFTER_COPY` (1.2's C24, C51C, C67B):
    `crates/larp-gpu/src/barriers/clampwait.rs` and its hooks in `barriers.rs` and `barriers/loom.rs`.
  - The counters `LARP_DRAIN_COUNT`, `LARP_BARRIER_NEED`, `LARP_BARRIER_TAGS` (1.2's C15-C31):
    `crates/larp-gpu/src/drains.rs`, `drains/hooks.rs`, `barriers/drainmap.rs`, `draw/drainsbind.rs` and their hooks.
- The drive bench (`LARP_DRIVE_BENCH`, off): `crates/larp-hle/src/benchfly.rs`, `benchfly/titlecalls.rs`, from the
  drive-bench patch (upstream larp 67a25de), with `crates/larp-gpu/src/abplace.rs`, its scorer `drive_score.py` (kept on branch `1.4-atlas`) and
  `docs/DRIVE-BENCH.md` by WhoTookCiips.

- Pipeline chunks (`LARP_CHUNKS`, branch `feat/pipeline-chunks`: `crates/larp-gpu/src/pipeline/chunks.rs`,
  `pipeline/make/chunked.rs`, the hooks in `pipeline/make.rs`, `larp_game::hooks::PlayerPosition`): from the
  pipeline chunks package (larp v2.1.3 based, 2026-12-07), given by the owner; the package names no author or
  licence and says it is from the larp build (VIctory fork) v2.1.3 (larp: GPL-3.0). Ported by meaning to
  larp-dilih's pipeline maker. The player globals' offsets are from Menyoo DX12's `config\rvas.json` for this
  exe; the packed position was checked by the package's author against the gtadb.org community map (its tiles
  CC BY 4.0, "GTA VI Map Tiles (CC BY 4.0) - map.gtadb.org"). The package's map viewer is not included.

- From GIMZZY's larp fork v3.0.0 (GPL-3.0-or-later, `COPYRIGHT-GIMZZY.txt`), fitted to larp-dilih:
  `LARP_RECORD_SIDE` (`crates/larp-hle/src/modules/recordside.rs`), `LARP_PRIORITY_BOOST`, `LARP_DENORMALS` and the
  title's `SetThreadPriority` (`modules/placement.rs`), `LARP_BULK_CORES` (`crates/larp-gpu/src/cpus.rs`),
  `LARP_FIRST_DRAW` (`pipeline/make.rs`, its creation-in-play part), `LARP_WC_KEEP` (`wcdemand.rs`),
  `LARP_HEAPL_KEEP` (`modules/heapkeep.rs`, its `1` mode; GIMZZY ported it from the old layer's
  `VICTORY_HEAPL_KEEP`), `LARP_MEMORY_SAVER` (`host.rs` `ram_idle_ms`; GIMZZY credits StarRock, GPL-3.0),
  `LARP_AUDIO_DEVICE_MS` (`modules/audio/device.rs`, the `Initialize` hook of its `audio/dev.rs`) and
  `LARP_NVPROFILE` (`nvprofile.rs`).

- Refused pipelines (`crates/larp-gpu/src/hostcaps.rs`; `retry_conservative` and `LARP_REFUSE_PIPELINES` in
  `pipeline/host.rs`; `indirect::guard`/`bound`; the device-removed data mark in `host.rs`; `translate_conservative`
  and `set_host_min_wave` in `larp-shader`) are ours, from DropItLikeItsHot (branch `fix/larp-refused-pipelines`),
  after a player's report on a larp fork; shared with other larp forks as a patch under GPL-3.0-or-later.

Ported into larp's translator (`crates/larp-shader/src/emit/levers.rs`, each off unless its switch is `1`):
- From DropItLikeItsHot (RicerBoy/DropItLikeItsHot, GPL-3.0-or-later), `crates/dilih-shader/src/emit/`:
  - `LARP_MINMAX_NONZERO` (its `minmax_nz.rs`, after Darner de329bf `DARNER_MINMAX_NONZERO`, GPL-3.0);
  - `LARP_BFE_NATIVE` (its `bfe_native.rs`, after Tidewalk's `bfe_native`, GPL-3.0);
  - `LARP_COLOUR_GUARD` (its `colour_guard.rs`: `DILIH_NAN_GUARD` with `DILIH_HDR_CLAMP`, the bound after Darner);
  - `LARP_BARRIER_UAV` (its `barrier_uav.rs`, after Tidewalk's `barrier_uav` by jarvixaiassistant-glitch, GPL-3.0-or-later);
  - `Module::float_k` in `emit/bitcode/opt.rs` (its `bitcode/opt.rs`).
- Keeping the XMA rings full (`LARP_AUDIO_PRIORITY`, `LARP_AUDIO_BUFFER_MS`, `LARP_XMA_HOLD_MS`, `LARP_XMA_REFILL`:
  `crates/larp-hle/src/modules/audio.rs`) is ours, ported from DropItLikeItsHot's crackle fix (commit a5bf04829,
  defaults from caa712a1b; `dilih-hle` `modules/audio.rs`), fitted to larp's two locks per context.
- An XMA frame read on across the end of its input buffer (`LARP_XMA_CARRY`, `LARP_XMA_KEEP_DRY`;
  `xma::read_frame_across` in `crates/larp-formats/src/xma.rs`, `modules/audio.rs`): ported from DropItLikeItsHot
  4da900355 and 1fa25c727 (`victory-formats` `xma.rs`, `victory-hle` `modules/audio.rs`), with their tests.
- The audio DSP's submissions in turn per stream, its status block of atomics (`crates/larp-hle/src/modules/dsp.rs`):
  ported from DropItLikeItsHot fba29a4a9 by fuzeofficial.
- DirectStorage (`crates/larp-hle/src/modules/dstorage/`) is ours where ported from DropItLikeItsHot: the
  decoded-result store written round under its cap with the index written aside and renamed over, and no growing
  under 20 GB free (ba9803b76, `DILIH_DSTORAGE_DISK_CACHE_GB`; into larp's `store.rs`, `LARP_DSTORAGE_CACHE_GB`),
  hits read straight into the destination (`LARP_DSTORAGE_HIT_DIRECT`) and the workers' stage timing
  (`LARP_DSTORAGE_STAGES`, in `stats.rs`) (0d6870a78), and `same.rs` (`LARP_DSTORAGE_SAME`, 36749795e), which
  DropItLikeItsHot took from readmet3xt-lab/foxhound's DSTORAGE_SAME switch (its 0433dc9, ad49c2d, d406463;
  GPL-3.0).
- DirectStorage's oldest batch first, costliest reads first, and one worker woken per read
  (`LARP_DSTORAGE_ORDER`, `LARP_DSTORAGE_WAKE`; `crates/larp-hle/src/modules/dstorage.rs`, with its tests):
  ported from DropItLikeItsHot d0150b1d7 (cherry-picked as its 49aacaa08), which took it from ReVIctory f49e421 by
  zeex64 (GPL-3.0, of the VIctory lineage); fitted to larp's lanes, staging limit and head-of-line bypass.
- BCPack's lanes on AVX2 (`crates/larp-formats/src/bcpack/avx2.rs`, the dispatch and tests in `bcpack.rs`;
  `LARP_BCPACK_SCALAR=1` turns it off): ported from DropItLikeItsHot e4d8ad75c (`DILIH_BCPACK_AVX2`), which
  ported readmet3xt-lab/foxhound's `lanes_slice_avx2`, `ModelTable` and `decode_symbol_model` (its 2262afb by
  Texbirds, "accelerate BCPack CPU decompression"; GPL-3.0). DILIH's `verify` mode is left out.
- From Darner (tyr0nsur/Darner, GPL-3.0), commits by cafe:
  - `LARP_LEGACY_NEUTRAL` (6f070e3, `rdna::NEUTRAL` with `DARNER_RDNA_FLOAT`'s legacy products);
  - `LARP_LEGACY_FINITE` and `Module::assumed_finite` (de329bf, `DARNER_LEGACY_FINITE`);
  - `LARP_MOVREL_WATERFALL` in `src/resource.rs` (de329bf, `DARNER_MOVREL_WATERFALL`);
  - `LARP_TILE_BALANCE_CAP`, off unless `1` (de329bf, `DARNER_SHADER_LOOP_LIMIT_OF`'s default for
    `CS_ShadowTileBalanceRTCost`; cafe measured 0.88 ms less a frame on an RTX 2080 Ti, but here it left
    16 x 16 shadow tiles as staircases, so it is off by default).
- Vendor support (`docs/vendor-support.md`; `crates/larp-gpu/src/vendor.rs` is ours). From gamingwithhomie/larp's
  `amd-test` branch (GPL-3.0): `LARP_LOOP_EXIT` and `LARP_JOIN_EDGES` (ca64b8f7f by ambrosia-works, after
  cool_fox 6becc5fc2 and 1e316adbe); by gamingwithhomie: `LARP_BVH_FENCES` and `LARP_FSR_VERSION` (63a8adf4b, the fences after
  Belobug's AMD fork 72e748ea and Darner's `builder_fences`), `LARP_FSR_AUTO_EXPOSURE` and `LARP_FSR_PRE_EXPOSURE`
  (e576f3f25, after lobomfz's xmem fork PR #442), the 1,000,000-view heap with `LARP_VIEW_HEAP=uncapped` (88f695029,
  after iceboerg00/larp-amd 45cc4f60); here the shader switches are on by default for AMD cards only. `LARP_MAD64_CARRY_DWORDS` is
  ported from DropItLikeItsHot (79c0c93f9, `DILIH_MAD64_CARRY_DWORDS`).
- The AMD retry for console wave64 compute programs a 64-lane host refused (`larp_shader::emit::translate`,
  `with_forced_wave32`): iceboerg00/larp-amd (GPL-3.0), 750aabb by larp-amd-fix, cherry-picked as ae8ef35. Its four
  replacement shaders' `WaveSize(32)` is made here at build time (`apps/larp/build.rs`), the sources not being in
  this repository.

From gamingwithhomie/larp (the larp community repository, github.com/gamingwithhomie/larp, GPL-3.0; branch
`port/larp-homie`): its fixes are cherry-picked with `-x`, keeping each author (translator, crash, saves, storage,
pipeline cache, readback and GPU CPU-overhead fixes; DualSense/DualShock 4 HID, adaptive triggers and PlayStation
prompts, b8c34eb5a). Hand-ported parts, credited in their commits:
- the AMD breakable-glass prepass skip and `LARP_LEAVE_OUT`, HDR10 output (`LARP_HDR`, `crates/larp-gpu/src/hdr.rs`,
  ported there from Darner) and live exposure (`LARP_EXPOSURE`): gamingwithhomie, dfb445b01;
- HDR fixes (GPL-3.0): the HDR10 scene plane as the present's base, Mathi5 (gamingwithhomie/larp 0271a2a76, #1146);
  premultiplied HUD over PQ and PQ-aware frame generation, ZerefDragnee1l (gamingwithhomie/larp 2e9e9fd87);
  `pq_encode`/`pq_word`, their ST 2084 tests and the HDR display pick, after Darner's `host/hdr.rs`
  (d416116ad, 0c5888c9d from Broadside-RT, 45faf75ff #129 by trustno1-coder);
- the DirectStorage and preload tuning switches (`LARP_DSTORAGE_STAGING_MB`, `LARP_DSTORAGE_WORKERS`,
  `LARP_PRELOAD_THREADS`): gamingwithhomie, 6ad6d8778.
- full keyboard and mouse without `bindings.ini` (`LARP_CONTROLS`, the Raw Input mouse look and `controls.ini`,
  `crates/larp-hle/src/modules/gameinput/mouse.rs`): gamingwithhomie, 6ad6d8778.
- the direct 1:1 mouse camera for `controls.ini`'s keyboard and mouse (`LARP_MOUSE_MODE`): the look hook is larp's
  own port of Darner's `mousehook.rs` (TrustNo1, GPL-3.0; `crates/larp-hle/src/mouselook.rs`), the same hook as
  gamingwithhomie's `LARP_MOUSE_CAMERA=direct` (41d8c5f1d by IndianStalker, PR #46); after it, the mouse on the right
  stick while the title has not run the look in 100 ms, and Alt held for the stick (449414335's `right_stick_mouse`,
  greedtv92). The vehicle camera's auto-centre hold (`LARP_VEHICLE_AUTO_CENTER`, `crates/larp-hle/src/vehicle.rs`):
  reduced from gamingwithhomie's `vehicle.rs` (cb4b72167 by r32601366, the 1.5 s `auto` mode 449414335 by greedtv92),
  itself from Darner.

In-game rebinding, F10 → Controls (#213; `crates/larp-hle/src/settings/controls.rs`,
`crates/larp-hle/src/modules/gameinput/binds/rebind.rs`, the live bindings store in `mouse.rs` and the replaceable
key caps in `crates/larp-game/src/prompts.rs` and `prompts/hook.rs`): after DelusionalWizard/Delusion (DelusionFix
v1.7.2, 5651802, GPL-3.0-or-later), itself from gamingwithhomie/larp and Darner (TrustNo1, GPL-3.0). Taken from it:
the key capture (wait for the confirming key's release, mouse buttons from window messages, Esc cancels, Delete
clears), the atomic save, the revision counter with a per-thread copy of the bindings, and the prompt drawings kept
by their bound keys. Ours: the section-aware writer, combinations, conflict warnings and the resets.

From the community repository gamingwithhomie/larp (GPL-3.0, the public mirror of larp with community PRs):
- PR #432 by Bruno Magalhães (brunofgmag), "Shaders: the tiled shadow programs translate exactly on 32-lane hosts"
  (commit 4f98d8ec0, itself ported from his earlier commit 077f9da): the six `CS_ShadowRenderTiledCascades*` /
  `MiscAlphaPPPC` programs moved from `Rule::LanePairs` to `STRIPPED_GONE`, and in `crates/larp-shader/src/ir.rs` the
  far-jump early-out, scalar phis followed by `without_skips(deep)` and parked pairs in reused lanes (`unspill`), with
  their tests (`ir/tests.rs`), and its `LOOPS_OPEN` list (`emit/by_hash.rs`), which opens the cautious half of
  the stall guard (ported from port/larp-homie) for those programs.
- PR #452 by ZerefDragnee1l, "skip 191ecaed66eea3b1 replacement on NVIDIA 616.x" (commit 3df749625): the NVIDIA driver
  version query (`Host::nvidia_driver_version`) and the skip in `shader_replace::apply`, narrowed to 616.x.
- PR #27 by yyc160, "Index outstanding DirectStorage destinations for pager reuse" (commit 9a25ae90e, merged as
  d5c2908ad; here 25304780c): `crates/larp-hle/src/modules/dstorage/destinations.rs`, the index of the queued reads'
  destinations the streaming pager asks (`destination_in_flight`), and its tests. The commit says it was
  AI-assisted; contributed under the repository's GPL-3.0.

From gamingwithhomie/larp, second port batch (branch `port/homie-fixes-2`; each commit names its upstream commit):
- gamingwithhomie: phone call audio (1250552dd): xapu `DECODE_CONVERT_OPUS`/`CONVERT_PCM` in
  `crates/larp-hle/src/modules/apu.rs`, the XMA2 overlap carry in `crates/larp-formats/src/xma.rs` and
  `modules/audio.rs` (fitted to the XMA rings fix above), `ApuHeapGetState`, the coprocessor table's spare entries.
- susu (860776819): the pipeline bar says "Loading cached pipelines" when the batch comes from the driver's cache
  (01fc8c85c; English only here, larp-dilih has no locales).
- yyc160: the window's picture keeps the run's output size when the UI plane is larger
  (3bde1023c, `crates/larp-gpu/src/output_mode.rs`).
- iws322112: replacement shaders built for both view heap sizes, the wide (2,097,152-view) variants in
  `heap-2097152/` and the larger heap only when every replacement has one (9c0d435c6; Rust and build side only,
  the HLSL is local); gamingwithhomie: no DXIL validator pin (c36328d1a).
- feng: opt-in NVAPI CPU-visible VRAM (`LARP_CVV=1`, F10 "NVAPI CPU-Visible VRAM (CVV)", off by default;
  `crates/larp-gpu/src/nvapi.rs`) for NVIDIA cards with a large BAR where D3D12 has no GPU upload heaps (54064444f).
From gamingwithhomie/larp (GPL-3.0-or-later; branch `port/community-features`), each credited in its commit:
- Monitors that are not 16:9: the letterbox / pillarbox (`planes::aspect_viewport`, `LARP_STRETCH`), c0b99185e by
  gamingwithhomie; the F10 menu and corner panels squeezed to keep their shape (`overlay.rs` `squeeze`), 8c1bd5396 by
  compl3xity1337.
- Native ultrawide output (`apps/larp` hooks `ultrawide_output`, the settings cave, `larp_core::NATIVE_OUTPUT`, the
  dxgi mode, the pillarboxed UI plane and the frontend viewport in `draw.rs`): 8e0097f14 by j, itself Darner's native
  output profile (GPL-3.0-or-later); here for every size wider than 16:9. The swap chain at the native size after
  3bde1023c by yyc160.
- Ultrawide HUD placement and scale (`crates/larp-gpu/src/hud_layout.rs`, the radar viewports in `draw.rs`,
  `hud_placement`, `hud_scale`): 1558f093c by Kassadd (its experimental virtual HUD not ported).
- `LARP_DISPLAY_MODE` (borderless at start): after 6ad6d8778 by gamingwithhomie and bd01a134e.
- First-person view (`crates/larp-hle/src/firstperson.rs`, `first_person`, F7, the camera selector's detour):
  93042a52c by Christopher Helmbold (PR #86 from SheppardX), with gamingwithhomie's merge fix 1d69211c2.
- NVIDIA CPU-visible VRAM (`crates/larp-gpu/src/nvapi.rs`, `LARP_CVV`): 54064444f by feng (PR #104).
- Skipping Bink movies (`crates/larp-hle/src/modules/bink.rs`, `LARP_SKIP_INTRO`, `LARP_SKIP_BINK`): eaf0d1c26 by
  niiniiniintje, from lobomfz/VIctory-xmem (0a4aadf, 25b1a09), written by C-GDev (fork PR 613).
- Mouse buttons bindable in `controls.ini` and the `melee` name: after d2a79dd64 by gamingwithhomie; the one-key Focus
  (`focus`, LS+RS): after c5b085494 by greedtv92.
- The log line naming every `controls.ini` path searched when none is found: 8e294100f by gamingwithhomie.
- From dfb445b01 by gamingwithhomie (HDR10, exposure and the AMD glass skip came earlier, see above; nv-profile is
  CNF's own `nvprofile.rs` here): keyboard key-cap prompts (`LARP_PROMPTS=keys`, fed controls.ini's keys as upstream's
  later `bound_keys` does) and the Z-ROX controller hold (`LARP_TRAINER`, `gameinput.rs` `menu_share`, from Darner /
  Zettrox's `cgbj-controller-hold.patch`).
From other public larp forks (all GPL-3.0; branch `port/other-forks`), each in a commit of its own that names
the fork's commit and keeps its author:
- Bad3r/larp (branch `linux-support`), by Bad3r: the range allocator's `slot_ensure` run under the title's own
  lock and `is_free_node` refusing 0xFFFF (ce57e0e9b, 21809aacd; after VIctory pull request 466 via larp-linux
  94fe1ed, 38dc0ce); 16-bit wave sums over the lanes that run on a 64-lane host (149dc4e1e, after larp-linux
  58d61c9 by Spel0 and f704fb9); a saved frame's rows read only to the last row's texels (86f424933); a released
  piece's queued uploads cancelled before its space rests (the `pieces.rs` part of d541cd53c).
- brunofgmag/larp (gamingwithhomie/larp PR #595), by Bruno Magalhaes (brunofgmag): empty texture heaps kept while
  the card has room (b776ea1bf; `crates/larp-gpu/d3d12ma/` changes marked `larp:`, `cardmem.rs`, `texheap.rs`).
- tomasoft/larp, by Tom Stefanou: 64-bit integer compares dword by dword (1c7f13e89, after
  Victory-Nvidia-optimized), here `LARP_I64_COMPARE_DWORDS`, on by default on AMD cards.
- larpcity/larp pull request #905 (open), by Lakanya, as TrinityForever15/larp-rdna2 carries it (9132ea6d1 port,
  75e58a00f type-safety fix, 69fcca0fd opt-in; by TrinityForever15): `LARP_KEPT_SWEEP`, stale view-heap slots let
  go of released buffers (`crates/larp-gpu/src/descriptor/keptsweep.rs`, `HostHeap::sweep_stale_kept`).
- TrinityForever15/larp-rdna2, by TrinityForever15: no global barrier from a texture access to COMMON
  (56861f089, `Global::global_takes`).
- java1202/larp (gamingwithhomie/larp PR #716), by java1202: oversized indirect dispatches split in four parts
  (780f73ff5, `indirect::SPLIT`).
- Resolutions (`crates/larp-hle/src/settings/resolution.rs`, 1.2.4): the shorthand sizes (`1440p`, `4k`, ...) after
  TrinityForever15/larp-rdna2 4acec1130 (ZerefDragnee1l's 655fba0ff), by TrinityForever15; every size off the title's
  own list made native (`resolution::native`) after tomasoft/larp 0fe7ec18b by Tom Stefanou; the indirect split's
  tests (`indirect.rs` tests) from Testarossa/larp fc92e7d52 (a023e58b1), by Testarossa (larpcity/larp PR #716); the
  back-buffer pool's waste break and 192 MiB floor (`backbuffer_pool`) from Bad3r's aaa6561e2. Lostwhr/larp
  8e0beb4c1 (native 2560x1080, the wider-than-16:9 branch) was here already.
DLSS frame generation (`crates/larp-gpu/src/dlssfg.rs`, `dlss.rs`, `streamline.rs`):
- The NGX path (the feature made and evaluated through NGX's core, `DLSSG.MultiFrameCount`/`MultiFrameIndex` for
  3x and 4x, shown and paced by larp) is CNF's, from larp's first import (f29cc5efb); larp's newer archive replaced
  it with Streamline, gamingwithhomie/larp kept it. It is the default again; NGX's frame generation capability
  is read with DLSS's (`fg_capability`).
- Streamline as an explicit opt-in (`LARP_FG_BACKEND=streamline` or `sl`; nothing of it loaded otherwise) follows
  gamingwithhomie/larp e79b2405e by r32601366 ("Streamline frame generation and Reflex backend, explicit opt-in");
  the Streamline integration itself stays CNF's (`streamline.rs`).
- The pacer's fixes are already here: "Skip superseded intermediate frames when the pacer wakes late" by yyc160
  (gamingwithhomie/larp ffa799bf7; here b86ea3bb8) and "pace shown frames from when the first generated one is
  made" by Oliwier Kulczycki (ba5dd55c0; here 8b9ecc3ed, `LARP_FG_PACE_MADE`).
- More swap chain buffers for 3x and 4x (`swap_chain_buffers`) after DropItLikeItsHot's victory-line commit
  04a98cb3b by dheerajc8073 (#1233, 8 buffers for up to 6x); here one more than the pictures shown per frame.
- The mods loader and MFG Unlocker loading (`apps/larp/src/mods.rs`; `LARP_MFG_UNLOCKER`, `LARP_MFG_UNLOCKER_DLL`,
  `LARP_NO_MODS`) are gamingwithhomie's, from gamingwithhomie/larp dfb445b01; the `winmm.dll` proxy handling (`load_all`,
  `load_winmm`; its delay-load is left out, larp.exe imports nothing of `winmm.dll`) and `LARP_HOST_NAME` (`apps/larp/src/host_name.rs`) are ABDULKADİR ATEŞ's
  (kadiratesdev), fc2b6b3b0. Here: a `winmm.dll` beside larp.exe counts as MFG Unlocker, `LARP_MFG_UNLOCKER=0` leaves it
  unloaded, and NGX's frame generation capability is logged with the unlocker's state. The MFG Unlocker DLL itself is
  a third party's and is not in the repository or the package.
- VISE (VI Script Extender) is letilav0's (github.com/letilav0/VISE, MIT). larp starts its `vise_core.dll` through the
  core's own `vise_core_bootstrap` entry, as VISE's `xinput1_4.dll` proxy does (`apps/larp/src/mods.rs`, `load_vise`),
  and the launcher's VISE Install downloads its release into `bin\vise\` when the player asks (`launcher/Vise.cs`;
  its MIT licence, with Luau's, comes with it in `bin\vise\licenses\`). The package does not include VISE, and
  none of VISE's code is in the repository.
- The colour without the interface for frame generation (`crates/larp-gpu/src/hudless.rs`, its hooks in `draw.rs`
  and `host.rs`, `DLSSG.HUDLess` and FSR's `hudless` in `dlssfg.rs`/`fsrfg.rs`) is SophieTheDoe's, gamingwithhomie/larp
  0739949c2 (itself after the victory line's hudless capture), with `LARP_FG_HUDLESS=0` from gamingwithhomie,
  334be942a. Here it is not taken while Streamline (which tags its own) generates.
- MVFG, the layer's own motion-vector frame generator for any card (`crates/larp-gpu/src/mvfg.rs`, `mvfg.hlsl`, its
  generator in `dlssfg.rs`, `frame_generator=mvfg`), is Yve's (omnicrash), gamingwithhomie/larp 8f9b63f9f (PR #98),
  ported there from the PS5 version's frame generator as `mvfg.hlsl` says; its `interface` pass is Iván's (7bee226a3).
- DittoSR as an upscaler (`LARP_UPSCALER=dittosr`) and frame generator (`frame_generator=ditto`), a second FidelityFX
  runtime beside AMD's (`ffx::Library`; `crates/larp-gpu/src/ffx.rs`, `fsr.rs`, `fsrfg.rs`, `dlss.rs`, `dlssfg.rs`,
  `apps/larp/src/run.rs`), is Iván's (vancete07), gamingwithhomie/larp 7bee226a3 (PR #170); here the upscaler is 4
  (3 is DLSS Ray Reconstruction) and `LARP_FSR_VERSION` applies to AMD's runtime only. DittoSR's DLL is a third
  party's and is not in the repository or the package. cf5e53051 (its i18n catalogs) has no counterpart here.
- Skodar: the Skodar frame generator (`crates/larp-gpu/src/skodar.rs`, DLSS frame generation through NVIDIA
  Streamline; larp-dilih 1.2.2 Skodar build), after Darner's Streamline driver; `skodar/abi.rs` taken from
  Darner (TrustNo1/Darner, GPL-3.0-or-later).
- Skodar: the store's result calls in `crates/larp-hle/src/modules/xstore.rs` (slots 0x110, 0x120, 0x190, 0x1b0,
  0x260) and their test, from the larp-dilih 1.2.2 Skodar build.
- Skodar: the F10 World page's options, from the larp-dilih 1.2.2 Skodar build (GPL-3.0-or-later): weather, season,
  weather lasts, clear weather, time of day and day length (`apps/larp/src/weather_pick.rs`, his `weather.rs`
  picker), field of view (`apps/larp/src/fov.rs`, `larp_gpu::dlssfg::dispatch_fov`), hide cursor
  (`gameinput/mnk.rs`); their state in `crates/larp-hle/src/world.rs`. First person: the game's view kept 2.5 s while
  getting in or out of a vehicle (`firstperson.rs` `settling`, `vehicle.rs` `seat`) and the mouse turning as fast in
  a vehicle as on foot (`mouselook.rs` `first_person_car`).
- ReTerryDavis: the game's hidden menus (`apps/larp/src/graphics_menu.rs`), from ReVIctory
  (github.com/ReTerryDavis/ReVIctory, GPL-3.0, `crates/victory-loader/src/graphics_menu.rs`, commits 36463abfb and
  32ee28981, 2026-12-05): the Graphics and Dev tabs, the text fallback and its English labels, the First-Person settings
  shown, the native FPS / CPU / GPU counter row, First Person in the View cycle and the driver's-head vehicle camera.
  Placed with larp's detours instead of its stubs. Not ported: its Ultimate Edition row (paid content; larp grants
  only owned add-ons), its Enable First Person row and Exit Game hook (larp's F7 and `exit_game` are the ones), and the
  Mouse Sensitivity and HDR unhiding (larp's own are the ones).
- StrangerIX: the F10 DualSense page, from his DualSense work on larp-dilih 1.2.3 (GPL-3.0-or-later; the PS5 handling
  in it is Darner's, TrustNo1/Darner #276): quiet in menus, strength, comfort, the trigger resistance and buzz
  switches, the trigger steps per vehicle class and on foot, the speed limit notch switch, the L2 brake click
  (`gameinput/ps5_trigger.rs` `shaped`, `playstation.rs` `title_triggers`, `motors`, `menu_quiet`,
  `larp_loader::vehicle_notch` `vehicle`, `set_speed_limiter`); the haptics' volume, boost, softening, plane
  turbulence, soft clip and shorter latency (`gameinput/haptics.rs` `Lift`, `Tame`, `Turbulence`, `soft_clip`,
  `latency_frames`); the debug log with F8 marks and the debug pictures (`playstation.rs` `diag_state`,
  `larp_gpu::capture` `snapshot`, `stamp`); the menu state without the look hook (`mouselook.rs` `STATE_BASE`);
  and larpcity #2154's probe guard (`capture.rs` `probeable`) carried in his patch. Merged onto our 1.2.4 DualSense
  work: our settings, the SDL3 path and the connect-later hooks kept; his intensity row is our `ds_trigger_strength`,
  his master switch our `ds_triggers` / `pad_rumble` / `ds_haptics`.
- cnf-extras public package (7 Dec), GPL-3.0-or-later; authors as stated in the package (additions to CNF's larp,
  source drop 67a25de, which is larp-base e2095cb27 here). Ported, each behind the package's own switch and off by
  default: `LARP_HEAP_AHEAD` (`crates/larp-gpu/src/heaps.rs`), `LARP_COPY_SLABS` and `LARP_ONE_MAKER`
  (`copyslab.rs`, its hooks in `shadow.rs`), `LARP_BUFFER_AHEAD` (`bufahead.rs`, its hooks in `descriptor/host.rs`),
  `LARP_CARD_WAIT` (`host/cardwait.rs`), the end-of-run summary lines (`stall.rs` `on_exit`),
  `LARP_VIEW_FINISH_GUARD` (`apps/larp/src/heap_events/view_guard.rs`), `LARP_FEED_ON_STALL`
  (`crates/larp-hle/src/stallfeed.rs`) and `LARP_RECSET_GUARD` (`recguard.rs`, itself from DILIH's, with the
  package's `hookguard.rs` around it). Here the card slabs are placed as our GPU-owned copies are (the
  enhanced-barrier API, a458e2ef9), and the package's report-only hooks (host stall, view hold, bus account, place
  line, RAM manager) are left out.

From larpcity/larp (the main larp project, github.com/larpcity/larp, GPL-3.0-or-later; branch `port/larpcity-123`):
commits after gamingwithhomie's v1.2.0, cherry-picked with `-x` keeping each author, adapted where larp-dilih
differs (noted in each commit): aptenstudio (3782be1c2, the exact wave32 rules for the shadow-mask, probe and
reflection programs), hederbrian (d241fd198), smacket (658645a97), Pavan Rikhi (1e2ebf448, `larp-core`
`switch.rs`), eyyun (56e8ad001, 419f724ad), vanya890 (c8cbcec70, bc426bfc8), Zeref / ZerefDragnee1l (e108d2478,
a9a94f505), ExzoTikStyle (ff772f36e, 297d8852c), P2xe1 (0b83a2186, 4e27c791e).

From CNF's larp source of 2026-12-07 (the owner's `CNF-larp-source-2026-12-07.zip`, GPL-3.0-or-later; branch
`port/cnf-1207`), each in a commit of its own naming its origin as that source credits it:
- the static sampler order on NVIDIA (`crates/larp-gpu/src/pipeline/samplers.rs`): larpcity/larp 3a4c0c782
  (#1858) by Oztürk Yunus, cherry-picked with `-x` (the source carries the same fix from DelusionFix 1.5.2);
- `LARP_SEND_AS_PREPARED` (`crates/larp-gpu/src/host/sendprep.rs`, taken whole, its hooks in `host.rs` and
  `queue.rs`): cnf-extras (`public-package-7dec`) by MackarelGhost, as the source ports it;
- `LARP_SCOPED_COPY_BARRIER`, `LARP_BARRIER_DEDUP` (`crates/larp-gpu/src/barriers.rs`), `LARP_DENORMALS`
  (`crates/larp-hle/src/modules/placement.rs` `console_float_mode`, off by default here) and the swap chain made
  again for a destroyed window (`host.rs`): DelusionFix (DelusionalWizard/DelusionFix 1.5.0 and 1.5.2,
  GPL-3.0-or-later), by DelusionalWizard, as the source ports them;
- `LARP_TILE_ALLOC_PATCH` (`crates/larp-shader/src/tile_alloc.rs`, taken whole, off by default here): DelusionFix
  v1.2.0 (833665428) by DelusionalWizard, as the source carries it.

From DelusionFix v1.6.0 (github.com/DelusionalWizard/DelusionFix, GPL-3.0, by DelusionalWizard; branch
`port/delusionfix-160`), each in a commit of its own, fitted to larp-dilih and off by default here:
`LARP_BYPASS_GAME_TAA` (`crates/larp-hle/src/settings.rs` `bypass_taa`, `crates/larp-gpu/src/dlss.rs`
`external_active`; DelusionFix carries it from CNF's larp source of 2026-12-07, `external_active` from larp 1.1.11
by gamingwithhomie); `LARP_EVEN_PACING` (`crates/larp-gpu/src/frame.rs` `even_pacing`, `even_begin`; from VIda-LARP
by Zelbrad, via larp-frontier and CNF's source); `LARP_KEPT_MAX_MB` (`crates/larp-gpu/src/mips.rs` `kept_cap`;
DelusionFix's budget-based kept-mip cap, which it credits to community larp 1.2).
`LARP_WATER_CLEAR=1` (`apps/larp/src/copyback.rs` `targets_a_clear`, `crates/larp-gpu/src/texevents.rs`
`zeroed`; the shallow-water clear DelusionFix credits to larp-dan; on by default there).

In 1.3, after DelusionalWizard/Delusion (DelusionFix v1.7.2, 5651802, GPL-3.0-or-later; branch
`feat/camera-director`): the camera director read (`crates/larp-hle/src/camdirector.rs`, `LARP_CAMERA_DIRECTOR`;
Delusion's `vehicle.rs` `is_cinematic_camera_active` and its director globals, in a file Delusion ports in part
from gamingwithhomie/larp and Darner by TrustNo1, GPL-3.0; the gameplay director's global also matches ReVIctory's
`graphics_menu.rs`).

From DelusionFix v1.7.2 (e7fcdccd0, GPL-3.0, by DelusionalWizard), in 1.2.4.1: the memory watch trims only past the
card's budget and its notice needs 3 looks in a row (`crates/larp-gpu/src/memwatch.rs`, with its tests). From
larpcity/larp #2544 (BeegSchmooze): `LARP_KEPT_MAX_MB` still caps the kept textures with no card budget reported
(`crates/larp-gpu/src/mips.rs` `kept_cap`).

From LarpCeption (github.com/larpalpatin/LarpCeption, by larpalpatin, GPL-3.0-or-later) and Delusion
(github.com/DelusionalWizard/Delusion, by DelusionalWizard, GPL-3.0-or-later), for 1.3 (branch `fix/mouse-fast-swipe`):
the fast-swipe mouse fix, adapted from LarpCeption d2f1ae8 (larpalpatin, GPL-3.0-or-later), by way of
DelusionalWizard/Delusion d81f6c1 (GPL-3.0-or-later): the engine-tick camera latch and the 350 ms stale window of the
look's hand-out (`crates/larp-hle/src/mouselook.rs` `same_tick`, `Latch`, `TAKE_STALE_US`; the 350 ms there only, the
look-or-stick choice keeps 100 ms) and the raw mouse input thread (`LARP_MOUSE_THREAD`, off by default;
`crates/larp-hle/src/modules/gameinput/rawthread.rs`). Ours: the thread as the only raw mouse registration, its
fan-out to `controls.ini`'s and `bindings.ini`'s mouse and the in-front gate. Not ported: d2f1ae8's anti-judder
(`LARP_MOUSE_SMOOTH`) and smooth look hold. After Delusion's DelusionFix v1.7.2 (5651802): the title's menus and
weapon wheel read once a poll for the raw mouse packets (`mouselook::refresh_ui_state`), written anew.

From LarpCeption (github.com/larpalpatin/LarpCeption, by larpalpatin, GPL-3.0-or-later), after 1.4 (branch
`port/lc141-a`), written anew for larp-dilih and on by default since 1.4.1 (`=0` turns each off): `LARP_PIPELINE_BUDGET_FIX`, the per-frame pipeline
wait budget that only the newest frame owns (`crates/larp-gpu/src/pipeline/make.rs` `budget_take_newest`), after
LarpCeption 57fa115, which names LarpCity (larpcity/larp) #4270 and #4283 as where the fix came from; `LARP_RT_LEAN`,
the one-pass bottom-level table and the pool of the builds' transient buffers (`crates/larp-gpu/src/rt.rs`
`live_lean`, `transient`), after LarpCeption 7dbdce8 (`LARP_OPT_RT_LIVE_LEAN`) and a521335 (`LARP_RT_TRANSIENT_POOL`);
and `LARP_RT_POST_BUILD_SYNC`, the post-build barrier's sync scopes (`rt.rs` `post_build_syncs`), after LarpCeption
a521335 (`rt_post_global(is_compute_list)`). The tests are ours.

From LarpCeption (github.com/larpalpatin/LarpCeption, by larpalpatin, GPL-3.0-or-later), commits 35bfab6 and a521335
(branch `port/lc141-b`): `LARP_LPT_DYNAMIC_POP` (on by default since 1.4.1, `=0` turns it off) (`apps/larp/src/subrender/lpt/dynpop.rs` and its
hooks in `lpt.rs`), after their `lpt_worker_lock_and_pick` at the worker pop's lock (0x43c42ac), `LARP_LPT_HOIST_DEP=cap6`
and the measured per-phase weights (`lpt_ema_*`) in `apps/larp/src/subrender.rs`; and `LARP_SUBRENDER_GANTT`
(`apps/larp/src/subrender/lpt/gantt.rs`), after their phase log and Gantt dump (`LARP_PHASE_LOG`, `LARP_GANTT_FRAME`,
`crates/larp-core/src/phase.rs`), written anew for the recording threads. Ours: GIMZZY's 60-number window and the raised
chunk reserve kept for every move, the cap counted over tasks moved at a batch's start and at a pop and taken from the
recording thread count, a keyed table of weights, and the tests (a model of the threads' waits).

From LarpCeption (github.com/larpalpatin/LarpCeption, by larpalpatin, GPL-3.0-or-later), for 1.4.1 (branch
`port/lc141-c`): the shader clean-up's guard that keeps a uniform and a non-uniform view-heap index apart
(`heap_index_kinds`, LarpCeption 57fa115, after LarpCity #1723; ours: `bitcode::opt::APART`,
`LARP_HEAP_INDEX_GUARD`, off) and the AMD copy-queue guard that sends overlapping copy runs one by one instead of
behind a global barrier (LarpCeption 4489814; ours: `LARP_AMD_COPY_BARRIER_GUARD`, off). Written anew on our merge
passes and `Host::copies_send`.

A community patch via nullpaste.org/rAgI_uV_eEkj (author not known; branch `fix/shadow-blocks`): the whole-wave
rules for the deferred lighting pass and the ray-traced local shadows trace pass, `OPT_PASSES`,
`LARP_SHADER_SAVE_ONLY`, and edits to six local replacement shaders (not in the repository). Its lane-pair rules
for eleven tiled shadow programs are left out: larp-dilih translates those in the stripped form (ef6f8cf13).

- GIMZZY's larp fork v3.0.0 (GPL-3.0-or-later; `COPYRIGHT-GIMZZY.txt` there, parts from Darner, GPL-3.0):
  `LARP_RT_STRUCT_CACHE` (`crates/larp-gpu/src/rt/cache.rs` and its hooks in `rt.rs`), `LARP_SLFG_*` (`dlssfg.rs`),
  `LARP_CARD_WAIT` (`crates/larp-gpu/src/host/cardwait.rs`), `LARP_INTERP_HIGH_HALF`
  (`crates/larp-shader/src/emit/interphigh.rs`; its lowering is Darner's fix, VIctory e29391f, as GIMZZY notes),
  `LARP_F16_NATIVE` (`crates/larp-shader/src/emit/f16native.rs`, `Lower::f16_short`), `LARP_CARD_RESERVE_MB`
  (`cardmem.rs`). Ported in part (report modes left out where noted in the code); no replacement shaders of it are here.

From larpcity/larp v1.2.6-rc.1 (github.com/larpcity/larp, prerelease of 2026-12-08, GPL-3.0-or-later; branch
`port/larpcity-126`, for 1.3), read from its source and ported by hand, adapted where larp-dilih differs:
- the spatial audio fallback (`crates/larp-hle/src/spatial_fallback.rs`, taken whole; its hook in
  `crates/larp-game/src/hooks.rs` `SpatialAudioInit` and `apps/larp/src/hooks.rs` `spatial_audio_init`);
- `LARP_RESIDENCY_PRIORITY` (`crates/larp-gpu/src/residency.rs`, taken whole, off by default here; its calls in
  `host.rs`, `heaps.rs`, `resource.rs`, `dlssfg.rs`, `mvfg.rs`, `sharpen.rs`, and `postfx.rs` as DelusionFix
  50d418533 tags it);
- `LARP_DESCRIPTOR_STRIPES` (`crates/larp-gpu/src/descriptor/host/stripes.rs`, taken whole), which larpcity
  credits to Darner 710852a, based on ReVIctory 74ff043;
- `LARP_TEXTURE_AT_CACHE` (`crates/larp-gpu/src/resource.rs` `texture_at`; keyed here by the description as asked).

From larpcity/larp v1.3.0 (github.com/larpcity/larp, release of 2026-12-09, and main to 2fb7dd361; GPL-3.0-or-later;
branch `port/larpcity-130`, for 1.3), read from its source and ported by hand, adapted where larp-dilih differs:
- #3951 by aptenstudio (Dr.Jumbled): `LARP_DSTORAGE_READERS` (`crates/larp-hle/src/modules/dstorage/readers.rs`, the
  reopened handles and the drive's seek-penalty query, behind a switch here; its tests adapted);
- #432 by Bruno Magalhães (co-author Pavan Rikhi), its last part: `LARP_UNSPILL_FALLBACK`
  (`crates/larp-shader/src/ir.rs` `unspill`, its two tests in `ir/tests.rs`); the rest of #432 was here already
  (VIctory 077f9da);
- #2282: `LARP_RT_INDEX_ALL_BLOCKS` (`crates/larp-gpu/src/bvh.rs` `packed_indices`);
- #3033 by egemego: `FenceRef` (`crates/larp-gpu/src/fence.rs`; `queue.rs` `Held`, `host.rs` `Late::Signal`);
- #3844 (via #4031; adeaab5, fe21e45): `names_the_same`, `sized_for` (`crates/larp-gpu/src/draw.rs`);
- #3546 (fab4a9d): `vertices_fit` (`draw.rs`);
- #3196 by staticman256 (from ReVIctory c8e29fa): `sampler_in_views` (`crates/larp-gpu/src/descriptor/host.rs`);
- #2389: the sync scope rules in `crates/larp-gpu/src/barriers.rs` `side`.

From vodka by skuza-oss (github.com/skuza-oss/vodka, v0.5.2 9ce1d88 to v0.5.4 901ec6c and 490597c; GPL-3.0-or-later;
branch `fix/vodka-053-132`, for 1.3.3 and 1.4), read from its source and ported by hand. Most are vodka's ports of upstream larp
fixes (larpcity/larp, GPL-3.0-or-later), credited here by their PRs; Clancy's copies were not used:
- #5466 by kdima8398-ctrl: a read lock's close leaves the open write lock's entry (`crates/larp-gpu/src/wcheap.rs`
  `unlocking`);
- #5490 by kdima8398-ctrl: the completion routine and queue taken before the status is published
  (`crates/larp-hle/src/modules/xasync.rs` `TaskCallback`, `XAsyncComplete`);
- #5461 by kdima8398-ctrl: `QueuedRequest`, a queued read's reference on its file
  (`crates/larp-hle/src/modules/dstorage.rs`);
- #5488 by kdima8398-ctrl: `Shifts<B>` owns its buffer (`crates/larp-gpu/src/descriptor/host.rs`);
- #5470 by kdima8398-ctrl: a removed or replaced buffer's copy retired after `BUFFERS`'s lock
  (`crates/larp-gpu/src/shadow.rs` `unregister_from`, `insert`);
- #5473 by kdima8398-ctrl: the unaligned bytecode read in `create_stream` (`crates/larp-gpu/src/pipeline.rs`);
- #5464 by gsucristo, its `PERFORM_UPDATE` check: `LARP_RT_UPDATE_CHECK` (`crates/larp-gpu/src/rt.rs`
  `update_matches`, `update_signature`); its cross-queue ordering was not ported;
- #5522 by Ortomanic: `LARP_VIEW_SLACK` (`descriptor/host.rs` `with_slack`);
- #5122 by liam-mcelhaney122: `LARP_MERGE_RETRY` (`shadow.rs` `take_stored`, `host/mapped.rs` `write_mapped`'s
  answer);
- #5504 by kdima8398-ctrl, with its fix #5664 (kdima8398-ctrl; taken from larpcity/larp, not in vodka 0.5.3):
  `LARP_HEAP_PASS_STAMP_AFTER` (`crates/larp-gpu/src/draw.rs` `HeapPass`, its tests adapted).
vodka's own and its contributors': the pipeline workers held to installed memory (vodka PR #209 by Ioneelll, there
from larpcity/larp; here `crates/larp-gpu/src/cpus.rs` `memory_cap`, the table our DirectStorage workers had, and
`pipeline/make.rs` `capped_by_memory`); the Streamline out-of-memory warning taken as given and the stepped-down
count (`crates/larp-gpu/src/streamline.rs` `dlssg`); `LARP_DLSS_VRAM_RESERVE_MB` (vodka PR #150 by NAJEMWEHBE;
`crates/larp-gpu/src/cardmem.rs` `placement_cap`); `LARP_FG_COPIES_FREE_ONLY` (vodka 0.5.2's held-set check,
`crates/larp-gpu/src/dlssfg.rs` `free_set`); `LARP_RT_UPDATE_NO_SIZE` (a lead from vodka 0.2.2); and
`LARP_REPLACE_FALLBACK` (vodka 490597c; `pipeline.rs` `unreplaced_translated`, `pipeline/host.rs` `made`; its launcher
half not ported).

From vodka by skuza-oss (github.com/skuza-oss/vodka, commit 225e47f, "#2563" in its message; GPL-3.0-or-later), for
1.3.3 (issue #340): the crowd and traffic density options, `crowd_density` / `traffic_density` and
`LARP_CROWD_DENSITY` / `LARP_TRAFFIC_DENSITY` (vodka's names): the title's five population density getters and their
entry bytes for build 1.0.2.1 (`crates/larp-game/src/hooks.rs` `Population`), the detours that multiply what they
return (`apps/larp/src/hooks.rs` `population`, `density_hook`) and the rule that a group not wholly placed stays at
1 (`crates/larp-hle/src/population.rs`). Ours: the hooks placed only when a density under 100% is asked at the start,
the 25-100% range, F10's World page rows; vodka's draw distance slider was not ported.

From vodka by skuza-oss (github.com/skuza-oss/vodka, v0.5.2 to v0.6.1, main at f6e2b6c; GPL-3.0-or-later; branch
`fix/fg-resume-14`, for 1.4; issues #320, #337), read from its source and ported by hand: the DLSS-G re-arm as two
presents, off at one and on at the next with the options forgotten in between (vodka's `dlssg_rearm`,
`crates/larp-gpu/src/streamline.rs`, #227 there), and the camera started anew at a re-arm; here Skodar's
(`crates/larp-gpu/src/skodar.rs` `rearm`), driven by our `crates/larp-gpu/src/fgresume.rs` `Rearm`, and the
Streamline path's stuck retry (`crates/larp-gpu/src/dlssfg.rs`). vodka's re-arm when the window gets the focus back
was not ported.

From vodka 0.6.1 by skuza-oss (github.com/skuza-oss/vodka, commit a3afc7a; GPL-3.0-or-later; branch
`fix/water-fringe`, for 1.4.1), read from its source and ported by hand into our placed alias pool
(`crates/larp-gpu/src/poolheap.rs` `pack`, `common_bytes`; off by default):
- the overlap limit, `LARP_ALIAS_OVERLAP_LIMIT` (vodka issue #215, vodka's port of larpcity/larp #1816 by hasmangreg
  and ivorycrayon): members that share a page overlap by no more than their common title bytes scaled to the host
  copies (`allowed_overlap`, and its test);
- the shoreline float pair kept apart, `LARP_SHORELINE_ALIAS_SPLIT` (vodka PR #443 by rison1337, vodka issues #295
  and #322: `is_shoreline_float_pair`, `incompatible_float_alias`, and its test). vodka's tiled layout of the pool,
  where it also applies the pair rule, was not ported; the random-pool and 1.4-equivalence tests are ours.

From vodka 0.5.5 by skuza-oss (github.com/skuza-oss/vodka, commit 8c65543; GPL-3.0-or-later; branch
`port/vodka-055`, for 1.4), read from its source and ported by hand:
- the right stick found to be a minigame's from the controls, `LARP_NATIVE_MINIGAME_POINTING` (vodka's
  `native_actions.rs`: the control's enabled bit, `[control + 0x158] & 2`, and the camera-look-disabled rule; here
  `crates/larp-hle/src/native_input/minigame.rs`, feeding our `MousePointing` path, stricter than vodka's: no
  camera mapping active at all is not taken, and only vodka's first six minigame names);
- the warm pipeline manifest, `LARP_WARM_MANIFEST` (vodka's port of LarpCity's, `gamingwithhomie69/larpcity`
  `pipeline/manifest.rs`; here `crates/larp-gpu/src/pipeline/manifest.rs`, off by default, its identity from our
  translator key, replacements and sampler places: `shader_cache.rs` `translator_key`, `shader_replace.rs`
  `identity`, `pipeline/samplers.rs` `identity` and `take_run_own`, `pipeline/blobs.rs` `take_last_name`);
- the game language option, `LARP_GAME_LANGUAGE` / `game_language` (vodka #231, building on megumiss's language
  work in vodka PR #137): the locale given where the title asks for the user's (`crates/larp-hle/src/modules/language.rs`,
  `GetUserDefaultLocaleName` in `kernel.rs`, XPackage's user locale in `xpackage.rs`); F10's row and the launcher's
  are ours;
- the launcher minimised while the game plays as a setting (vodka 0.5.5's, on by default there too; ours already
  minimised, the row and `launcher/PortedRows.cs` `Minimizes` are new);
- the pipeline progress panel's switch, `LARP_HIDE_PIPELINE_BANNER` (vodka #223; `crates/larp-gpu/src/pipeline/make.rs`
  `hide_banner`, the launcher's Advanced row in `launcher/PortedRows.cs`).

From vodka 0.6.1 by skuza-oss (github.com/skuza-oss/vodka, commit a3afc7a; GPL-3.0-or-later; branch
`port/vodka-passes`), read from its source and ported by hand, on by default since 1.4.1 (`LARP_VODKA_PASSES=0` turns them off):
- eleven of its translator clean-up passes (its `crates/larp-shader/src/emit/bitcode/opt.rs`:
  `collapse_invariant_wave_waterfalls`, `coalesce_raw_loads`, `rewrite_interval_scan_loops`, `hoist_heap_handles`,
  `fold_uniform_wave_reads` with `wave_uniform_set`, `narrow_raw_loads`, `simplify_cfg` (after larpcity/larp#3758),
  `fold_simple_diamonds` (after OceanDrive 73a5cfdb78), `merge_linear_blocks`, `simplify_select_trees`,
  `dedup_barriers`, and their tests and its interpreter of random programs), each a pass bit of its own and all of
  them with `LARP_VODKA_PASSES` (`crates/larp-shader/src/emit/bitcode/opt/vodka.rs` and `vodka/`). Ours asks for more
  before some of them change a program: a value a loop that lanes leave apart made is not alike after it, a
  uniform heap handle moves up only on an index alike there, address bounds are proved without the host's tables,
  and the lookup loop is shared over the lanes that run and keeps its first round;
- a mesh program's own counts, `LARP_MESH_EXACT` (its `crates/larp-shader/src/emit/meshexact.rs` and
  `meshcounts.rs`, the live form only; here `crates/larp-shader/src/emit/meshexact.rs`).

From vodka 0.6.1 by skuza-oss (github.com/skuza-oss/vodka, main at a3afc7a9efc494d1eb05b530003071f0ca55211d (a shallow
copy: the earlier commits are not named), with 0.4.0's water foam fix and the later skin Z-fighting fix; GPL-3.0-or-later; branch
`port/vodka-fastfp`), read from its source and ported by hand, on by default since 1.4.1 (`=0` turns it off): `LARP_FAST_FP`, vodka's `FAST_FP` and
`FAST_MUL_LEGACY` lowering (`LARP_SHADER_OPT` bits 512 and 256 there). The writer's `fast` flags outside the strict
cone, `strict_fp_insts` and `may_be_non_finite` (vodka's `emit/bitcode.rs`; here `emit/bitcode/fastfp.rs`, with clip
and cull distances added to the strict outputs and `LARP_FMA_SPLIT`'s multiply and add kept strict), the strict
outputs set in `Shader::finish` (`emit/shader.rs`), and in `emit/lower.rs` the one-op `legacyF32ToF16` narrowing,
`max_min` without the two-zeros test, `med3` as a clamp, `trig_turns` without the exact tests and the legacy multiply
as a plain product behind the class-test and non-finite guards (vodka's `emit/lower.rs` `f16_bits`, `max_min`,
`med3`, `trig_turns`, `legacy_mul`). vodka's clean-up passes under fast math and its `FMad` contraction were not
ported.

From VODKA 0.6.1 by skuza (skuza-oss, github.com/skuza-oss/vodka, commit a3afc7a; GPL-3.0-or-later; branch
`port/vodka-shaders`, for 1.4.1): nine of its hand-written compute replacement shaders, `2dc364df5d3278b8`,
`940c2635dc1312f4`, `34fb51b8a0312e82`, `0908c3a85098c08c`, `a25ed0e3d4d521ba`, `f0c91b4d2578f5bf`,
`1aa247ed3653b616`, `b1317a69b11072be` and `eae3498e6553afa8`, with its `view_heap_layout.hlsli`, copied unchanged
(local, not in the repository: `<hash>.compute.vodka.hlsl`; only their compiled `.dxil` ship), read with
`LARP_VODKA_SHADERS` (on by default since 1.4.1, `=0` turns it off). vodka's changelog lists `b1317a69b11072be` with its port of larpcity/larp's shader optimizer
work (#3145, #3096, #3121, #1965). The idea of `LARP_FAST_REPLACE` (our ray-tracing replacements without `precise`;
kept on the programs vodka keeps it on) is vodka's too; the twins are made locally by a script. Ours: the two switches
and the variants' loading (`crates/larp-gpu/src/shader_replace.rs` `Extras`, `apps/larp/build.rs`). vodka's 0.6.0
local light march (`6697dff15287e544`), which its 0.6.1 retired, was not taken.

From Nipeno's launcher 1.3.4 (pull request #2 on the development repository, branch `launcher/1.3.4`; GPL-3.0-or-later;
branch `port/launcher-pr2-14`, for 1.4), read from its source and ported by hand into 1.4's launcher:
- the console defaults (`launcher/Defaults.cs` `ConsolePresets` and `DefaultsForm`: the first start's question and
  Settings > Graphics > Console defaults...; the dilih, PlayStation 5 and PS5 Pro buttons are the owner's), the Ray
  tracing row's console tags and marks without issue numbers (`launcher/RenderMarks.cs`), and in larp
  `ConsoleDefault::tag` / `console_tag` and `Mark::short` (`crates/larp-game/src/settings.rs`, F10 in
  `crates/larp-hle/src/settings.rs`);
- the first Prepare after an update or a Bring over with `--used-only`, and Bring over carrying the whole cache
  (`launcher/Prepare.cs`, `launcher/CarryOver.cs` `CacheParts`);
- the window's place and size remembered (`launcher/Placement.cs`), `--print-env` writing nothing;
- `emit/lanes.rs` in the shader translator's sources with `crates/larp-shader/tests/sources.rs`, `SHA256SUMS.txt`
  beside the release zip (`scripts/package-testers.ps1`), and F10 text fixes.

From larpcity/larp's AMD builds (github.com/larpcity/larp, `release/amd-v1.2.4`, GPL-3.0-or-later; branch
`fix/amd-no-live-quads`, for 1.3): `LARP_NO_LIVE_QUADS` and its default for AMD cards under Windows, larpcity/larp
PRs #353 and #430 (`crates/larp-shader/src/emit/mod.rs` `NoLiveQuads`, the effective value in
`crates/larp-gpu/src/shader_cache.rs`'s key, the start line in `vendor.rs`). Found missing here, and ported in a patch
that fixed the crash on an RX 7800 XT, by jacklmfa0 (#286 on RicerBoy/DropItLikeItsHot).

From larpcity/larp commit e63f5f1 (github.com/larpcity/larp, GPL-3.0-or-later; branch `fix/amd-heap-first-lane`, for
1.4): `LARP_HEAP_FIRST_LANE`, a pixel shader's uniform heap index read from the first lane before the heap clamp, on by
default on AMD cards under Windows (`crates/larp-shader/src/emit/shader.rs` `heap_handle_as`, `emit/mod.rs`
`heap_first_lane`, the effective value in `crates/larp-gpu/src/shader_cache.rs`'s key), by weidana678 for larpcity/larp
#151 and #636, after iceboerg00/larp-amd 5d7f95f (iceboerg00). Found missing here after a device loss on an RX 9070 XT,
and ported to 1.3.2 with its tests, by simo292a (#345 on RicerBoy/DropItLikeItsHot); written again on 1.4 from that
port and the upstream commit.

From larpcity/larp's audio fixes (github.com/larpcity/larp, main to 2026-12-10, GPL-3.0-or-later; branch
`port/larpcity-audio`, for 1.4), read from each commit and ported by hand, one commit each:
- 1cb795d23 (#4912) by s3lverd: a voice's XMA overlap carried to its next context at full precision, and its test
  (`crates/larp-formats/src/xma.rs` `Carry`, `a_loud_stream_goes_on_in_another_decoder_unchanged`).
- 247b813bc by Mike (eaglescoutmaster) and f4980f31c (#5577) by Assaf112: a carry checked whole (block lengths,
  finite samples) before `Decoder::resume` resets anything.
- 4869b4756 (#2428) by RedactedMule, co-authored by Bad3r, after larp-linux 9a144f3: `next_frame` stops at the 0x7fff
  end-of-packet sentinel, and its test.
- 01fc66140 (#2036) by Antoan Peychev (AntoanBG3): an Opus drain or flush with no input decodes nothing
  (`crates/larp-hle/src/modules/apu.rs` `Stream::convert`), and its test.
- 69d088d8c by ABDULKADİR ATEŞ: `LARP_AUDIO_LOCK` (`crates/larp-hle/src/modules/audio.rs` `lock_audio_pages`). Ours:
  the pages locked outside the heap's lock, the quota grown by the block (and 64 MiB once), the cap taken atomically.
- e902f10e0 (#2264) by Kisanae: `LARP_DSP_AVX2`, the AVX2+FMA complex multiply-accumulate, written again for our
  interleaved spectra (`crates/larp-hle/src/modules/dsp/mac.rs`).

From Nipeno's pull request #289 on the public repository (RicerBoy/DropItLikeItsHot, "Write the fed graphics heap in
place", on 1.2.4.2, head f65b93bdc, GPL-3.0; branch `port/pr289`, for 1.3), read from its commits and ported by hand,
every new switch off by default; README "PR #289 ports" lists them. By Nipeno: the fed heap written in place and its
marks rule (`LARP_HEAP_DIRECT`; `crates/larp-gpu/src/heapfeed/direct.rs`, `heapfeed.rs` `put_direct`,
`host/buffers.rs` `uav_buffer_in_mapped_heap`, `shadow.rs` `fed_copy`), the announcements-in-the-air measurement
(`heapfeed/air.rs`) and the card check, buffer objects written in place (`LARP_OBJECT_DIRECT`;
`shadow/objdirect.rs`), the settings-reader fixes (`LARP_UPSCALER=0`, `LARP_CAPTURE_RUN`), the card marks
(`LARP_CARD_SPLIT`, the title's non-draw work, a list close), `stall::lock`, the list reset zones, the per-draw
counters made cheap, `LARP_CPU_SAMPLE_START` and the input scripts' `warm+` times. Ours: the marks numbered by the
host submission's cut (for 1.3's submit-ahead) with the cut waiting for the bytes of writes decided before it, a
copy's mark pending until a take records its submission (the PR's `started + 1` could read as landed too early), the
`LARP_CARD_MAP` check, the objects' marks in a box of their own, and the tests of the rule.

From sozialamt's pull request #272 on the public repository (RicerBoy/DropItLikeItsHot, "perf 1.2.4.2", GPL-3.0-or-later;
branch `port/pr272`, for 1.3), read from its commits and ported by hand, every switch off by default; README "PR #272
ports" lists them. By sozialamt: the exact DXIL folds and lowering (`LARP_DXIL_EXACT`, `crates/larp-shader/src/emit/
bitcode/opt.rs`, `lower.rs`), the ray-tracing build stats, top batch and barrier trims (`crates/larp-gpu/src/rtbuilds.rs`,
`rt.rs`), `LARP_BARRIER_SUBSUME` (`barriers.rs`), `LARP_SUBMIT_TRIMS` (`host/trims.rs`, `staging.rs`, the retirements),
`LARP_COPY_PARALLEL` (`host/copyrec.rs`), `LARP_DRAW_DEDUP`'s refresh cache (`draw.rs`), `LARP_BIG_CARD_COPIES`,
the pipeline tiers (in 1.3 as PR #261's `LARP_DEFER_UNUSED_COMPUTE`) and `LARP_PSO_CSV` (`pipeline/make.rs`, `apps/larp/src/translate.rs`), and the paired bench
(`scripts/bench-ab.ps1`, `bench-read.ps1`, PowerShell here). The community work it carried, each named in its commit:
- eyyun: #1477 and its saturation fix (`LARP_INDIRECT_CLAMP_FAST`, `indirect.rs`); #1450 (residency priorities) was here
  already (`LARP_RESIDENCY_PRIORITY`); #1526 and #1566 (seqlocks in `regions.rs`, `finals.rs`) are not ported (the
  heap-range checks are lock-free here already with `LARP_HEAP_RANGES_LOCKFREE`); #1602 (heap-feed copies joined) was
  here already as `LARP_HEAPFEED_COALESCE`;
- Logan: #1230 (`LARP_OPT_SKIP_UNTOUCHED_LISTS`, `host.rs`, `query.rs`, `list.rs`, `barriers.rs`);
- vanya890: #2378 (`LARP_UNMAP_AFTER_COPIES`, `host.rs` `tiles_send`); #2389 was here already;
- RussianSanta12: #1952 (`crates/larp-hle/src/modules/files.rs`: the path fixes, `LARP_FILES_FAST_DRIVES`);
- RedactedMule / Bad3r: #1836 (`draw.rs` `forget_heap`, `memory.rs`, `descriptor.rs`);
- HyDRAdmt: #1735 (`descriptor/host.rs` `give_back`);
- SnakeD / staticman256: #3196, here already (`sampler_in_views`);
- Pavan Rikhi: #2537 (`copystat.rs` `realloc`);
- egemego: #3033, here already (`FenceRef`);
- GIMZZY: the exact `f16_short` path (with `LARP_DXIL_EXACT` and `LARP_F16_NATIVE`);
- gamingwithhomie/larp: #1065 (root constants by changed words, `LARP_DRAW_DEDUP`), #1824 (`LARP_DSP_REAL_FFT`,
  `crates/larp-hle/src/modules/dsp.rs`); #1537 (buffer-object bounds) not ported;
- larpcity/larp: #1557 (draw state set once, `LARP_DRAW_DEDUP`; the List7 calls), #1161 (`LARP_EARLY_COPY_SIGNAL`),
  #1716 (macro-tile detile, `LARP_DETILE_LUT`, `crates/larp-formats/src/texture.rs`); #484 (`LARP_HOST_FLOAT`) not
  ported (the PR withdrew it).

sozialamt (PRs #353-#356 on the public repository, RicerBoy/DropItLikeItsHot, on 1.3.2, GPL-3.0-or-later; branch
`perf/shader-prs-353-357`, for 1.4): shader translator speedups, ported from each PR's diff, one commit per PR, every
switch off by default. By sozialamt: `LARP_F16_HOST_ROUND` (#353: the host's `fptrunc` to `half` for narrowings to
nearest even, the `half` type and native 16-bit flags in `crates/larp-shader/src/emit/bitcode.rs`, `shader.rs`,
`lower.rs` `f16_host`, and its proof over every f32 on the card, `emit/f16host_tests.rs`, `f16host_prove.hlsl`);
`LARP_SMEM_VEC` (#354: multi-dword `s_buffer_load` and `global_load` as one `rawBufferLoad` of up to four dwords,
`lower.rs` `raw_load_dwords`, and its card test against the old form);
`LARP_EXCHANGE_OPT` (#355: two-dword exchanges in one round, `lower.rs` `exchange_halves_2`, LDS dwords per exchange
site and the trailing barriers that every way back crosses another barrier for, `bitcode.rs` `prune_trailing_barriers`,
and its card test);
`LARP_LDS_ONE_HALF` (#356: the meeting before an LDS write that only one half of the console wave makes left out,
`lower.rs` `lds_half`, `lds_run`, and `lanes.rs` `half_atoms_in`, `group_thread` for groups of several console waves).
Ours: the 16-bit flags dropped when the clean-up removes the last 16-bit value (#353); only barriers
that wait for the group, not a fence alone, count as crossed (#355).

From larpcity/larp's open pull requests (github.com/larpcity/larp, GPL-3.0-or-later; branch
`port/upstream-prs-124`, for 1.2.4): read from each PR's diff and ported by hand, one commit per PR naming it and
its author:
- #2120 by scratchyone: `LARP_VRS` (`crates/larp-gpu/src/vrs.rs` and its list slots).
- #2112 by scratchyone: `LARP_BATCH_TRANSITIONS` (`crates/larp-gpu/src/barriers.rs` `title_transitions`).
- #1925 by MoonYueya (after #481 by ZerefDragnee1l): `LARP_WARM_ROOT_SKIP` (`pipeline/blobs.rs`
  `pass_over_if_on_disk`, `pipeline/host.rs` `serialize_root_signature`).
- #2133 by amazedturnip: checked arithmetic in `apps/larp/src/agility.rs` `exported_sdk_version` (and its tests).
- #2161 by amazedturnip: `crates/larp-pipeline/src/cache.rs` `create_tmp`.
- #2096 by egemego: `LARP_W32_DST_READS` (`crates/larp-shader/src/emit/lower.rs` `lane_uniform_with`, the DPP
  write masks; switch in `emit/levers.rs`).
- #2095 by egemego (in part): `LARP_ISA_EXACT` (`crates/larp-shader/src/emit/lower.rs` `src_bits`, the
  `v_mov_b32`/`v_cndmask_b32` and `v_cvt_rpi_i32_f32` paths; switch in `emit/levers.rs`).
- #2073 by RussianSanta12 (after #1017 by Doffi4), in part: `LARP_TEX_BLOCK_MB` (`crates/larp-gpu/src/texheap.rs`
  `block_for`), `LARP_ALIAS_RESIDENCY` (`poolheap.rs` `high_residency`).
- #2136 by 4ledmt and #1122 (merged upstream) by skid: `LARP_STREAM_AUTO` (`crates/larp-gpu/src/pager.rs`
  `auto_stream_budget`, `card_memory`).
- #2004 by egemego: `LARP_RT_SANITIZE` (`crates/larp-gpu/src/rt.rs` `DECODE`/`POSITIONS` guards, `decode_limit`).
- #2010 by egemego, in part: self-copy and zero-flag depth clear guards, `resolve_range_fits`
  (`crates/larp-gpu/src/list.rs`).
- #2035 by egemego: `crates/larp-hle/src/modules/lifecycle.rs` `close_request`.
- #2111 by scratchyone: `LARP_DLSS_CROP_PADDING` (`crates/larp-gpu/src/dlss.rs` `crop_grid_padding`).
- #1774 by AntoanBG3: `crates/larp-gpu/src/copyback/readbacks.rs` `compare_seqlocked`, `begin_land`/`finish_land`/
  `finish_upload` (and its tests).
- #553 by dot-mike: `LARP_TINT_FIX` (`apps/larp/src/tintfix.rs`; its empty-slot test made exact with `vpabsb`).
- #2811 by cafeoh, tests by PoPoGH (#3112): the host's zero added to every user-data row of graphics stages on NVIDIA
  (`crates/larp-shader/src/emit/shader.rs` `USER_ZERO`, `lower.rs` `user_at`, tests in `emit/user_zero_tests.rs`;
  branch `fix/nvidia-user-data`). Adapted: the vendor from `set_host_vendor`, `LARP_NV_USER_ZERO=0` added.
- #3096 by eipastel (head c45ddd142, for 1.3, branch `fix/local-shadows-236`): `LARP_SHADOW_ATLAS_LAYOUT` (the
  ray-traced local shadows' atlas as `value << 2 | class`): the four code rules of the two translated writers
  (`crates/larp-shader/src/emit/by_hash/shadow_atlas.rs`, words and reasoning theirs), the layout change of the seven
  replacements (made locally as `<hash>.compute.atlas.hlsl`, not in the repository) and its test
  (`crates/larp-shader/tests/shadow_atlas.rs`, adapted). The switch, the `.atlas` variants' loading
  (`crates/larp-gpu/src/shader_replace.rs`, `apps/larp/build.rs`) and the 6-bit clamp of the denoisers are ours.
- #3092 by muffincobra (head 852b90639, for 1.3, branch `port/perfstack`): `LARP_TEX_EARLY`, mip handles' textures
  made early on one thread with count and byte caps (`crates/larp-gpu/src/texearly.rs`: `Ahead`, `Early`,
  `Undrained`, `EarlyTrack` and their tests; `crates/larp-gpu/src/texevents.rs` `Hosted::make_texture`,
  `make_early`, `bytes_estimate`). Adapted: behind a switch, in a file of its own, taking the place of
  `LARP_TEX_AHEAD` when both are on.
- #2910 by Jordanmuss99 (head 9bd4f5754, for 1.3): `LARP_ANISO_16` (`crates/larp-gpu/src/aniso16.rs`, the 16x
  static sampler places `TITLE_ANISO16` and `seeded_at` in `crates/larp-gpu/src/pipeline/samplers.rs`). Adapted: the
  switch read by `larp_core::switch`, the promotion in a file of its own.
- #3895 by Akspro2006 (head 8c7ab4e2d, for 1.3): `category_budget` and its test (`crates/larp-gpu/src/pager.rs`).


For 1.2.4 (branch `next/1.2.4`):
- sov87 (PR #209, github.com/sov87/larp-weather-fix): the dynamic weather and season fixes, `LARP_WEATHER_FIX`
  (`apps/larp/src/weather.rs`, `crates/larp-game/src/hooks.rs`).
- Bad3r/larp (branch `linux-support`), commit 631cbf0f1 (from larp-linux 9a1a24e): the back-buffer pool size and the
  removed unused-space break (`apps/larp/src/hooks.rs`, `crates/larp-game/src/hooks.rs` `backbuffer_pool`).

Quality-of-life ports for 1.2.4 (branch `feat/qol-124`), each GPL-3.0-or-later like larp:
- larpcity/larp #1010 by Geckomacabre (head c7b36fd18): photo mode's photos saved (`crates/larp-hle/src/modules/display.rs`
  `take_screenshot`, `crates/larp-gpu/src/capture.rs` `photo`). Adapted: the folder lookup lives in `capture.rs`; a
  photo reads the read-back buffer only to the last row's texels, as saved frames do here.
- larpcity/larp #1871 by reqlay (head 35c5dee85): first-person field of view (`crates/larp-hle/src/firstperson.rs`
  `install_fov`, `crates/larp-game/src/hooks.rs` `FirstPerson::finalize`). Adapted: one value, no vehicle row; the
  option is `Target::Extra(Extra::FirstPersonFov)`.
- larpcity/larp #613 by muhammed-aksoy (head 2f72d3bad): Exit Game (`crates/larp-hle/src/exitgame.rs`, the call in
  `crates/larp-hle/src/modules/dstorage.rs` `unpack`). Adapted: off by default behind `exit_game`, the build hash
  checked, the binding patched only once the slot is ours.
- larpcity/larp #1889 by Anon0ne (head f42c0ba95): stuck mouse buttons let go
  (`crates/larp-hle/src/modules/gameinput/mouse.rs` `release_buttons_let_go`).
- larpcity/larp #1890 by Anon0ne (head 8dac5986f): the cursor clip kept
  (`crates/larp-hle/src/modules/gameinput/mouse.rs` `keep_clipped`). Adapted to this tree's client-area clip.
- larpcity/larp #1538 by vanya890: the cursor hidden in pad-only mode
  (`crates/larp-hle/src/modules/gameinput/mouse.rs` `should_hide_pad_cursor`).
- hawttawtyprincess's larp fork, commits 930b8f00c and e286b5dad (launcher 1.0.6/1.0.7): the idea of checking the game
  folder when it is picked (`launcher/Launcher.cs` `Settings.MissingGameFiles`); written anew for this launcher.
- Bad3r/larp (branch `linux-support`), commit 57242d189 (from larp-linux 8c32f20): `LARP_OWNED_DURABLES`, falling back
  to `LARP_OWNED` and `VICTORY_OWNED_DURABLES`, invalid ids logged and skipped (`crates/larp-hle/src/modules/xstore.rs`
  `owned_source`, `parse_owned`). Adapted: ids must be 12 letters and digits; settings.ini's `owned_addons` last; the
  asked-ids line and the launcher row and F10 About row are ours.
- The default keyboard layout is the owner's own keymap (`crates/larp-hle/src/modules/gameinput/keymap.txt`, from
  another larp build's key mapper, preset 6). The aircraft test (`crates/larp-hle/src/vehicle.rs` `is_aircraft`) and
  the flying and vehicle keys' pad inputs follow larp-frontier v2026.12.07.RC1 (`vehicle.rs`, `mnk.rs` `seat_pad`;
  GPL-3.0-or-later, from gamingwithhomie/larp and Darner by TrustNo1).

Keyboard and mouse in 1.2.4 (branch `feat/kbm`):
- Night6767/native-truekeys (github.com/Night6767/native-truekeys, MIT, (c) 2026 the truekeys contributors: Night6767,
  on FiveNine's truekeys): the native keyboard and mouse engine (`Night6767/src/native_input.rs` as
  `crates/larp-hle/src/native_input.rs`, kept as written with only its glue changed; `Night6767/src/native.rs` as
  `crates/larp-hle/src/native.rs`), the action names and layout of its `native-bindings.ini` (larp's bindings made
  from controls.ini, `binds.rs` `NATIVE`), its in-play finding that headlights are B tapped, and FiveNine's
  extended-key scan codes from its larp patch (`gameinput.rs` `extended_scan`). Its licence text ships in
  the package's `licenses/native-truekeys` (from `crates/larp-hle/native-truekeys-LICENSE.txt`). Its map mouse, menu hover and key-cap images are not taken (larp has its own).
- The pad inputs of the game's actions (holster, objective, detonate, radio and vehicle menu, headlights, duck,
  switch shoulder, scope zoom, the weapon wheel's item steps, the parachute) checked against ShirkNeko1/larp's
  `keymap_default.tsv` (GPL-3.0, with SnakeD, shirkneko, Nicolas Ferreira), larp-frontier's README (cuddlyblanket),
  larpcity's controls (Kadir Ates, #1207 and #1458) and modeape's `LARP_SCROLL_SCOPE_ZOOM` (larp-hybrid, c49199c16).
- The bicycle's vehicle type (8) from the type list of Darner's mousehook by Elijah Rosen (SandBar-developer/
  VIctory-SandBar 2f0b541b5, GPL-3.0).

From cuddlyblanket/larp-frontier (github.com/cuddlyblanket/larp-frontier, GPL-3.0-or-later), for 1.2.4 (branch
`port/frontier`), each ported by hand:
- dddba1532: `LARP_UPSCALER_SCALE` by a mode's name (`crates/larp-hle/src/settings.rs` `choice_named`).
- 9f414d87d, in part: short key taps kept until read (`crates/larp-hle/src/modules/gameinput/taps.rs`), itself from
  gamingwithhomie's larp 1.1.8 (`gameinput/taps.rs`, GPL-3.0).
- 9f414d87d, in part: the cursor hidden while a pad plays (`crates/larp-hle/src/modules/gameinput/padcursor.rs`), from
  CNF's larp 2026-12-06e; here off by default, a settings.ini / F10 option.
- 7cf416bd8: button prompts by the input used last (`crates/larp-game/src/prompts/hook.rs` `Mode::Auto`,
  `larp-core` `pad::note_input`, `larp-hle` `mouselook::moved_lately`); here `button_prompts = auto` (1.3 RC4).
  With 4b46e2e40's rising-edge stick rule (DelusionFix 1.6.0, DelusionalWizard).
- c1a7ca039: the monitor choice (`crates/larp-gpu/src/monitor.rs`, the window's place in `host.rs` `make_window`);
  here a settings.ini / F10 option, the frame cap's use of it left out.
- 2ceb1584b, ba376285f, in part: the RTX 40 multi frame generation unlock (`crates/larp-gpu/src/mfg_unlock.rs`, CNF's
  larp 2026-12-07, after dashdogy/MFG-Unlocker, MIT: its `ngx_mfg_gate.h` branch and `patcher.cpp` maximum); here off by
  default, a settings.ini / F10 option, also on the Skodar path, and left to the MFG Unlocker mod where that is loaded.
- e3236731d, in part: DLSS features of destroyed contexts reused (`crates/larp-gpu/src/dlss.rs` `SPARE`, `spare_fits`);
  here behind `LARP_DLSS_REUSE=1`, the first frame on a reused feature reset.
- 70710131f, 9eda4bcbe, 3e28436d7, b5214a66d: the frame cap and smooth pacing (`crates/larp-gpu/src/framecap.rs`); here
  both off by default, settings.ini / F10 options, the presents always paced (no Reflex limit), the auto cap on the
  monitor of `monitor` (c1a7ca039).
- a2dc2ee10, 4b46e2e40, in part: the HDR tone mapping before the HUD (`crates/larp-gpu/src/tonemap.rs`; the layer's
  constants in `shader_replace.rs`, `pipeline/host.rs`, `draw.rs`; `.hdr` names in `apps/larp/build.rs`), itself after
  sov87/hdr-larp (GPL-3.0-or-later: its PS_Composite tone mapper, grading and PQ shoulder bypass, the shaders kept
  locally, not here) and RenoDX by clshortfuse (MIT: RenoDRT and the grading's conventions); here off by default, read
  from a folder of its own (`replace-hdr`).
- The dark title bar (`crates/larp-hle/src/modules/theme.rs`, as frontier carries it from Darner's `theme.rs`, GPL-3.0-or-later).
- For 1.3 (branch `fix/fg-cap-fixes`), from cuddlyblanket's write-up of frontier's frame generation and frame-rate cap
  fixes: 6a4495c, frame-rate caps above 60 reaching the frame clock (`crates/larp-gpu/src/frame.rs` `ask_frame_rate`,
  the 30-300 `frame_rate` choices); f25442f, the settings file's cap winning over `LARP_FRAME_RATE`
  (`crates/larp-hle/src/settings.rs` `load`); fe826c2, sync interval 1 at default with variable refresh
  (`crates/larp-gpu/src/host.rs` `variable_refresh`, `LARP_NO_TEARING`); and the write-up's item 9, the swap chain's
  resize keeping its buffer count and `LARP_SWAP_BUFFERS` (from larp-amd 4.6.1; `dlssfg.rs` `at_least_buffers`).
- RC1's PS5 controller work, as frontier carries it from larp 1.2.0 (by way of CNF's larp 2026-12-07; first written for
  lobomfz/VIctory-xmem PR #273, GPL-3.0-or-later): the title's trigger effects decoded and encoded for the DualSense
  (`crates/larp-hle/src/modules/gameinput/ps5_trigger.rs`, taken whole), its light bar target and the per-target
  decoding in `playstation.rs` `capture`, the #875 rule against a trigger left at resistance 1, the USB haptics
  (`gameinput/haptics.rs`; here off by default, a settings.ini / F10 option), the R2 vehicle notch
  (`crates/larp-loader/src/vehicle_notch.rs`) and the PS5 rumble curve (`crates/larp-loader/src/ps5_rumble.rs`),
  taken whole, and the release of the triggers on exit (`gameinput.rs` `shutdown`, the console handler). Sending the
  effects through SDL3, the release on focus loss, the trigger strength and `larp pads` are ours.
- The memory speed check of `advisor.rs` (`apps/larp/src/advisor.rs`, its SMBIOS parser and tests).
- `larp zip-logs` (`apps/larp/src/ziplogs.rs`: its zip writer, text decoding and tests; the folders and a redaction in
  any case ours).
- b99a4868a, in part: key-cap prompts from `bindings.ini` (`crates/larp-hle/src/modules/gameinput/mnk.rs` `prompt_keys`).
- bdbfdeb50, in part: the ray-tracing positions pass's transform read once a thread, the structures' map behind a
  read-write lock, the empty structure's and the counts' addresses kept (`crates/larp-gpu/src/rt.rs`, CNF's larp
  2026-12-07).
- bdbfdeb50, in part: `LARP_RT_NARROW_BARRIERS` (`crates/larp-gpu/src/rt.rs` `uav_barrier_for`), here off by default.
- 327d704 (the memory write-up's `cardmem.rs`): the video memory limit (`vram_limit`, `ask_percent`), by cuddlyblanket;
  here one place makes the budget the lowest of the system's, `--card-budget`, the limit and the memory watch's hold
  (`cardmem::bound`).
- 327d704 (the write-up's `kept_texture_cap.rs`): the kept-texture cap on cards of 12 GB or less, on by default, by
  cuddlyblanket after DelusionFix 1.6.0's cap (DelusionalWizard, community larp 1.2); merged with our `LARP_KEPT_MAX_MB`.
- For 1.3 (branch `port/frontier-exp2`), from v2026.12.08-exp1 and -exp2 (tag v2026.12.08-exp2, 4c263b0), each
  ported by hand: `LARP_HAIR_SHADOWS` (`crates/larp-shader/src/emit/by_hash.rs` `HAIR_SHADOWS`, a cache-key tag of
  its own here); the reciprocal rounded where a rounding reads it (`crates/larp-shader/src/emit/lower/rcp.rs`, its
  tests taken whole; LarpCity #3251), here with `LARP_RCP_ROUNDED=0`; `LARP_LEGACY_MUL=fast` (`emit/levers.rs`,
  after Darner #304, TrustNo1, GPL-3.0); software ray tracing, opt-in (`emit/sites.rs`
  `host_ray_queries`, `LARP_SOFTWARE_RT=1`, logged from `crates/larp-gpu/src/hostcaps.rs`; after
  gleb4456's LARP-no-rtx-fix, no code taken); and from larp-amd 4.6.1 (iceboerg00, GPL-3.0-or-later) as frontier
  carries it: the tile mappings behind the copy queue and the span checks (`crates/larp-gpu/src/sparse.rs`,
  `LARP_TILES_AFTER_COPIES`), the driver compiler guard and compile log (`crates/larp-gpu/d3d12ma/seh_guard.cpp`
  taken whole, `src/pipeline/blobs/guard.rs`; here `LARP_COMPILER_GUARD` on by default on AMD and Intel cards, off on NVIDIA),
  `LARP_DSTORAGE_FILE_READS` (`crates/larp-hle/src/modules/dstorage/reads.rs`). From LarpCity 1.2.6-rc.1
  (larpcity/larp, GPL-3.0-or-later) as frontier carries it: the owned copies' shared heaps
  (`crates/larp-gpu/src/ownedslab.rs`, taken whole with its tests; here `LARP_OWNED_SLABS=1`, off by default),
  the shader-cache publish race (`crates/larp-pipeline/src/cache.rs`, #2219), the `LARP_STACKS` clamp
  (`crates/larp-loader/src/stacks.rs`, #3250) and the other replacement folders named (`shader_replace.rs`, #2918).
- For 1.3 (branch `port/frontier-rc7`), from v2026.12.09.RC7 (tag v2026.12.09.RC7, 2c32b54; its fixes in 78119f6,
  "2026.12.09 RC1"), each read from the diff and ported by hand, off by default: the PQ output's rebuilt hash
  `76cf21306691cd0c` and its finding that hdr-larp's shoulder bypass (sov87, GPL-3.0-or-later) never loaded under
  it (`crates/larp-gpu/src/shader_replace.rs` `REBUILT_PQ_OUTPUT`, `LARP_HDR_PQ_REBUILD`; the shader a copy of our
  local `6c948c6e56430fb7.pixel.hdr.hlsl`, kept locally as the others); the HUD mask's Auto, off under FSR frame
  generation (`crates/larp-gpu/src/hudless.rs` `wanted`, `LARP_FG_HUDLESS=auto`; here it follows the generator
  running, not the one chosen at the start); and the Ray Reconstruction retry's log line (`crates/larp-gpu/src/dlss.rs`
  `resetting`, `create_context`, under `LARP_RR_FIXES=reset`). Its other fixes of that list were here already or do
  not apply: the Ultra row's NaN guard and the three Ray Reconstruction fixes came with PR #248 from the same source
  (`LARP_RT_Q3_NAN_GUARD`, `LARP_RR_FIXES`; global illumination Ultra is held at High, so players never reach the
  Ultra row); the local shadows' boot guard (lamp shadows are Medium at least from the first settings apply, never
  off at boot); and the frame-rate-60 file (the launcher writes `frame_rate` at every Play, 60 by default, and
  `launch.ps1` gives `LARP_FRAME_RATE=60` while the file says default).
- For 1.4 (branch `feat/kbm-frontier`), larp-frontier's mouse and keyboard taken whole in place of larp-dilih's own
  (owner, 2026-12-10: "wipe all our kbm code"), from cuddlyblanket/larp-frontier at ef61a14 (2026-12-10,
  GPL-3.0-or-later, git.gtahub.st/cuddlyblanket/larp-frontier), by its authors: cuddlyblanket; gamingwithhomie (the
  keyboard stand-in pad and Raw Input look, `mouse.rs`, 6ad6d87, b5e09e0, 03efd5b, b39145e; key-cap prompts, b8c34eb);
  and the larp-amd-fix commits (464871e, 1000b1d, 623705c: Darner's mouse and keyboard switch and its bindings.ini
  beside the package). What it carries, as its CREDITS.md names it: native-truekeys (Night6767, MIT, FiveNine's
  truekeys within it; `crates/larp-hle/src/native_input.rs`, `native.rs`; licence in
  `crates/larp-hle/native-truekeys-LICENSE.txt`), Darner (TrustNo1, GPL-3.0: the `bindings.ini` format, `mnk.rs`, the
  world map's mouse `mapmouse.rs`), Gimzzy larp 2.0.0 (GIMZZY, GPL-3.0-or-later: the 1:1 look and aim, the menu
  pointer, the map drag, F2, the vehicle camera's auto-centre: `mouselook.rs`, `menumouse.rs`, `vehicle.rs`), and
  LarpCeption d2f1ae8 (larpalpatin) by way of Delusion 2.0.0 (DelusionalWizard, both GPL-3.0-or-later: fast swipes).
  Files: `crates/larp-hle/src/{mouselook,mapmouse,native,native_input,vehicle}.rs`,
  `crates/larp-hle/src/modules/gameinput/{mnk,mouse,menumouse,taps}.rs`, `crates/larp-hle/src/settings/binds.rs` (its
  F10 Bindings page, fitted to our menu as `settings/controls.rs`), `crates/larp-gpu/src/mousetrace.rs`, F2's free
  pointer (`crates/larp-gpu/src/host/window_mode.rs`), `crates/larp-game/src/prompts.rs` and `prompts/hook.rs`, the
  presets `presets/default.ini` and `classic.ini` (here `gameinput/bindings.txt`, `bindings-classic.txt`), and its
  launcher's Controls tab (PowerShell) and `launch.ps1` wiring, rewritten in C# (`launcher/KeyBindings.cs`). Kept from
  larp-dilih on top: the pads' values fed to native input's sources (issue 240, 1.3 RC4), the pad's pictures by the
  kind of pad used last, `hide_cursor`, and the first-person camera's vehicle states.
- For 1.4 (branch `feat/wheel-capture-14`), suren1013 (PR #342): wheel pointer that holds between polls; F10 capture
  arming/tap buffer idea (RicerBoy/DropItLikeItsHot PR #342, head e5a5ce5b7, GPL-3.0-or-later; its `radial.rs` and
  `rebind.rs`). Re-written on 1.4's code, no code copied: the weapon wheel's pointer in `mnk.rs` (`WheelPointer`,
  `LARP_WHEEL_POINTER`, off by default, with its own radius instead of `step_distance`), and F10's key capture in
  `settings/binds.rs` (`Capture`, `Taps`; `LARP_BIND_CAPTURE=old` for the way before), which only notes the window's
  key messages and passes every one on to the window. Then (branch `feat/pr342-more-14`), from the same PR: its
  held-input quarantine and its Alt+mouse menu stick, again re-written on 1.4's code with no code copied: keys held as
  a menu, the pause screen or the map closes wait to be let go (`modules/gameinput/keyhold.rs`, `LARP_KEY_QUARANTINE`,
  off by default; unlike the PR only at a menu's close, after a menu open 150 ms or more, and never the move keys),
  and the mouse as the menus' right stick while the `StickMouse` key or a free Alt is held (`mnk.rs`, `native.rs`
  `set_menu_stick`, `LARP_MENU_STICK_MOUSE`, off by default).

GPU fixes for 1.3 (branch `fix/gpu-125`), read from each change's diff and ported by hand, one commit each:
- larpcity/larp #1818 by setsumi-vrc (head 891281889, GPL-3.0-or-later; from victory-7900xtx 0c155d3): the 1x1
  mid-grey stand-in for plain 2D texture views that wait for an upload or are unmade (`crates/larp-gpu/src/host/neutral.rs`,
  `crates/larp-gpu/src/descriptor/host.rs` `neutral_for`), instead of null views that read
  as green.
- larpcity/larp #2259 by laranjeirajulianoo (head 8f4524d6c, GPL-3.0-or-later): the copy-source barrier around a
  readback item's copy (`crates/larp-gpu/src/list.rs` `copy_into_block`, `barriers.rs` `resolve_subresource_layout`,
  `host.rs` `layout_of_now`, `resource.rs` `layout_of`).
- funkyraptorzz/funk-larp 13fdf3c31 by finn (github.com/funkyraptorzz/funk-larp, GPL-3.0), that change alone: the full
  UAV barrier before the ray-tracing instance-table pass (`crates/larp-gpu/src/rt.rs` `record_jobs`) with
  `LARP_RT_NARROW_BARRIERS=1`.
For 1.3 (branch `perf/cpu-ports`), each ported by hand:
- DelusionalWizard/DelusionFix (GPL-3.0-or-later, by DelusionalWizard; both after Thanos-Larp 5.5.1's `regions.rs`):
  470320b4d, owned-memory checks without a lock and its randomized test (`crates/larp-gpu/src/regions.rs`
  `OwnedTable`, `OwnedFast`; here `LARP_OWNED_LOCKFREE=1`, off by default); 72d090b27, the heap ranges in an add-only
  set (`regions.rs` `RangeSet`; here `LARP_HEAP_RANGES_LOCKFREE=1`, off by default).
- GIMZZY's guide fixes (2026-12-07, GPL-3.0-or-later): the kept-view sweep over a list (`crates/larp-gpu/src/descriptor/
  stage.rs` `LISTED`; here `LARP_KEPT_LIST_SWEEP=1`, off by default), the packed index header read once and the
  records' buffer reused (`bvh.rs`), the reused `viewed` list (`draw.rs`).
- cuddlyblanket/larp-frontier v2026.12.07.RC1 (GPL-3.0-or-later, by its authors): the hitch log (`crates/larp-gpu/src/
  hitch.rs` and its notes in `pipeline/make.rs`, `dlss.rs`, `dlssfg.rs`, `host/meter.rs`); here 50 ms by default.
  From v2026.12.07.RC6: the buffered file reads (`crates/larp-hle/src/modules/files/opens.rs`, the flag rewrite in
  `modules/files.rs`, DirectStorage's opens left as given in `modules/dstorage.rs`), which frontier took from GIMZZY
  larp V4 (GPL-3.0-or-later); here `LARP_FILES_BUFFERED=1`, off by default. The cursor clip set only when Windows
  dropped it (`crates/larp-hle/src/mouselook.rs` `set_captured`); here `LARP_CLIP_ONCE=1`, off by default.

- From gamingwithhomie/larp v1.2.0 (GPL-3.0-or-later; release 2026-12-06, `main` 05e5f00aa), one commit here per
  upstream commit, each naming it: translator fixes by owsware (R32_UINT shadow and raster classifier tables,
  1903165d2, ca5137864, b7a19c6c7, eae4837ec), c4k3ss (CS_ShadowRenderTiledMiscCB as lane pairs, a813d7904; not kept in 1.3, the stripped form stays),
  viceframe (textureLoad.i32 for integer views, permlane/bitwise typing, 0a53b798e, 8f45a5cdb), Kal0s-design
  (descriptor joins after a per-lane skip, heap-picked buffer atomics, 0d2f75b8c, 214411c55, 0eeeb0867,
  431c053b4, 4e4e0051e), Arno (structure mark for light-record heap slots, d6fd4bfcd, layer half), Logan
  (RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES, 7e0a7f086); bit-exact faster translation by SteamEngineAmur (5ed69ae7a,
  17f7c2f20, 5da094267, 2c7209f45, 841b6702d) and ExzoTikStyle (`emit/lower/perm.rs`, efc9db1f5, b4c4d5921);
  ZOT (swap chain remade for a destroyed window, 95df3387d: here DelusionFix's, already in, is kept and only
  its clearing of the shown window is taken), smacket (queue suspend/resume, e428eb9bd),
  notaxeltv (DualSense trigger release, 0152f1528), Bud-Open (`LARP_TEXTURE_AT_CACHE`, 1b3a83d58;
  `LARP_COPY_MEMO`, 8ea289721), Kal0s-design (switches read trimmed, 39f2d1ae7, 4078af669, 56aa6ab56).
  `emit/lower/valu.rs` is lower.rs's vector ALU part moved out unchanged (ours), for the file size limit.
- From gamingwithhomie/larp v1.1.10 (GPL-3.0), for 1.3 (branch `fix/purple-fringe`): a placed view's slot made
  again at the title's create (a398502ab, #939, by Morphberry), here with `LARP_PLACED_REMAKE=0`.

From cuddlyblanket/larp-frontier v2026.12.07.RC1 (the release's source, GPL-3.0-or-later), for 1.3 (branch
`port/remaining-125`), each ported by hand and off by default here:
- `LARP_VIEW_SHAPES` (`crates/larp-gpu/src/descriptor/setnames.rs`, taken nearly whole, and its hooks in
  `descriptor.rs` and `descriptor/stage.rs` `per_frame`), which frontier ports from cnf-extras by MackarelGhost
  (`public-package-7dec`, GPL-3.0-or-later); `LARP_OWNERLESS_VIEWS` (`descriptor.rs` `entry_kept`,
  `free_ownerless`), frontier's.
- `LARP_BLOB_QUEUE_MB` (`crates/larp-gpu/src/pipeline/blobs.rs` `writer_cap`, `reserve_bytes`), `LARP_UPLOAD_TRIM`
  (`crates/larp-gpu/src/staging.rs` `trim`, `Usage`, with its test; `trim_uploads` in `shadow.rs` and `heapfeed.rs`)
  and `LARP_SNAPSHOT_POOL_CAP` (`shadow.rs` `give_back`, `trim_pool`): as frontier carries them from DelusionFix
  1.4.0 and 1.5.2 (DelusionalWizard, GPL-3.0-or-later), via CNF's larp 2026-12-07.
- `LARP_DYNAMIC_DEPTH_BIAS` (`crates/larp-gpu/src/pipeline/host.rs` `host_raster`, `shadow_pipeline`; `host.rs`
  `enhanced_barriers`, `HostList::list9`; `draw.rs`, the bias set at every draw as frontier fixed it): DelusionFix's,
  via CNF's larp 2026-12-07 and frontier.

From funkyraptorzz/funk-larp (github.com/funkyraptorzz/funk-larp, GPL-3.0-or-later), by finn, for 1.3 (branch
`port/remaining-125`), off by default here: the copy queue's early kick, uploads on the graphics queue and the
high-priority copy queue (`LARP_EARLY_COPY_KICK`, `LARP_DIRECT_COPY_KB`, `LARP_COPY_QUEUE_HIGH_PRIO`;
`crates/larp-gpu/src/host/copykick.rs`, `small_and_heap_send` and `copies_send` in `host.rs`, `perf_flags.rs`), its
13fdf3c, made opt-in in its ae1b13f, fitted to larp-dilih's copy path; the frame clock held to the frame-rate cap
(`LARP_RATE_FLOOR`; `crates/larp-gpu/src/frame.rs`, the apply hook in `crates/larp-hle/src/settings.rs`), its c705f19.

From GIMZZY's guide fixes patch (2026-12-07, GPL-3.0-or-later, made on GIMZZY's larp fork), for 1.3 (branch
`port/remaining-125`), fitted to larp-dilih and off by default here: `LARP_KEPT_BY_HEAP` and `LARP_TEXHEAP_PACK` (the per-heap byte count
and best fit in `crates/larp-gpu/d3d12ma/shim.cpp`, `texheap.rs` `heap_of`/`heap_used`, `mips.rs` `heap_plan`),
`LARP_HEAPFEED_UNLOCKED` (`heapfeed.rs`) and `LARP_GLOBAL_TABLE_LOCKS` (`apps/larp/src/hooks.rs`; the lock-ordering
rule is ours).

From NoneNameDev/SomeRandomGame (github.com/NoneNameDev/SomeRandomGame, GPL-3.0-or-later; `LICENSE` there is the GPL
v3 text, its README says "or later"; by Nikz, a fork of larp with a launcher), reviewed at fe70f62 for 1.3 (branch
`port/srg`), fitted to larp-dilih: the fed graphics heap's lead lines for typed views in its first lines
(`LARP_FED_LEAD`, on; `crates/larp-gpu/src/fedlead.rs`, `shadow.rs` `on_element`/`fed_copy`, `Host::uav_buffer_in_heap`),
and off by default: the base and interface planes in one draw (`LARP_FUSED_COMPOSITE`; `planes.rs` `fused`), the
declared ranges by map (`LARP_SUBMIT_LEAN`; `crates/larp-gpu/src/host/lean.rs`), adjacent fed heap uploads in one copy
(`LARP_HEAPFEED_COALESCE`; `heapfeed.rs` `Feed::queue`, `staging.rs` `try_extend`), unchanged picked slots left in place
(`LARP_PICKS_SAME`; `draw.rs` `Picked::same`), the 75/25 frame generation interval and the sleep-then-spin waits
(`LARP_FG_PACE_SMOOTH`, `LARP_PRECISE_WAIT`; `dlssfg.rs`, `frame.rs`, `perf_flags.rs`), the sweep behind flights
(`LARP_SWEEP_BEHIND`; its 8dbf8b5), the relay and pacer threads above normal (`LARP_RELAY_PRIORITY`; its c96c663), staged
view slots back after the running submissions (`LARP_STAGED_FENCE`; `descriptor/stage.rs`); and, always on, no vector
per list for the submission's backs and writes and no move of the retired list when nothing finished (`host.rs`). Reviewed
again for 1.3 (branch `perf/srg2`), on by default: a finer texture level shown only once its copy ran on the card
(`LARP_LEVELS_AFTER_COPY`; its 82d9a95, `texevents.rs` `publish`/`published`), the water reflections' temporal
resolve skipped (`LARP_SKIP_WATER_RESOLVE`; 82d9a95, `pipeline.rs`), the DirectStorage workers at normal priority
(`LARP_DSTORAGE_PRIORITY`; its c7b0920, `dstorage.rs`); and from its RTX 3060 profile the idea of DLSS's CNN preset
on RTX 20/30 cards (`dlss.rs` `presets`); and, off by default, the loop-invariant code motion and the further
constant identities of its f15bdec (`LARP_DXIL_OPT`; `crates/larp-shader/src/emit/bitcode/opt.rs`), there also moving
buffer reads, here arithmetic only.
per list for the submission's backs and writes and no move of the retired list when nothing finished (`host.rs`).

Picture fixes from other larp forks, for 1.3 (branch `port/forks-gfx`), each read from its source and ported
by hand, one commit each naming it:
- larpcity/larp PR #2998 by geektechniquestudios (head 1205bba, GPL-3.0-or-later): `LARP_FOG_TILE_BOUNDS`, the
  bounds check in the fog tile classifier (`crates/larp-shader/src/emit/by_hash/fog_tile_bounds.rs`,
  `fog_tile_guard.rs`: words and reasoning theirs) and its test (`crates/larp-shader/tests/fog_tile_bounds.rs`,
  taken whole). The switch is ours.
- larpcity/larp PR #3531 by BeegSchmooze (head d0bbeac), carrying #2404 and #2410 by vanya890 (GPL-3.0-or-later):
  `LARP_WATER_LDS_GUARD`, two more programs guarded as `IDLE_LDS_READS` (`by_hash.rs` `WATER_LDS_GUARDS`). The
  switch is ours.
- larpcity/larp PR #3362 by moistman7 (head 7e5a294, GPL-3.0-or-later), the patch found by SASKOMANDO in SAS CNF
  LARP LAUNCHER 1.4.2 (GPL-3.0, its `sas` branch, 3c3ed03): `LARP_TURN_LIMIT` (`crates/larp-game/src/hooks.rs`
  `Hooks::turn_limit` and its test, `apps/larp/src/hooks.rs` `turn_limit`, its call in `run.rs`), taken as it is.
- larpcity/larp PR #2978 by isitrunningonounce (commits by randomguy, head 0c7833f, GPL-3.0-or-later):
  `LARP_EXEC_LOAD_SKIPS`, wave-wide scalar-load skips (`crates/larp-shader/src/ir.rs` `without_scalar_load_skips`,
  `live_values`, the `left` end test; `emit/mod.rs` `exec_load_skips_enabled`, `terrain_producer`; `emit/lower.rs`
  the group dword; `emit/by_hash.rs` `rules_for_program`, `TEST_RULE`; tests in `emit/buffer_tests.rs`), fitted to
  larp-dilih's `strip`.
- larpcity/larp issue #3845 by garlique (the fixed source attached there, on larpcity main a832093, GPL-3.0-or-later):
  `LARP_THICK_SLABS`, thick 3D textures stored as addrlib stores them, every depth slab with the whole mip chain
  (`crates/larp-formats/src/texture.rs` `thick_slabs` and its uses in `tiled`, `offset`, `walk`; the test
  `thick_3d_slabs_repeat_the_chain_at_the_slab_stride` and its expected sizes theirs, fitted to our layout code).
  The switch is ours.
- larpcity/larp PR #2941 by BenjaminEmag (head 4200226, closed upstream because larpcity's main lacks #432, which
  larp-dilih has; GPL-3.0-or-later): `LARP_LOCAL_SHADOW_CLASSIFIER`, the whole-wave rule for
  CS_RTConstantCostShadowsTileClassificationNormalCones (`by_hash.rs` `LOCAL_SHADOW_CLASSIFIER`, its comment theirs).
- `LARP_INTERP_HIGH_HALF` on by default, as larpcity/larp PR #2095 (egemego, its `v_interp_*_f16` modifiers part),
  larpcity commit 7b6f7c77 (carried by toussoul/larp 1e3cd5ff7) and hereweareagain12345-afk/larp 5483ffcd6
  ("blocky smoke/fire/blood/car-window fix") ship the same lowering always on (all GPL-3.0-or-later).
- `LARP_TILED_SHADOWS=pairs` (`by_hash.rs` `TILED_PAIRS`, `pairs_of`): the programs and the lane-pair form of
  larpcity/larp PR #2586 by aptenstudio (head 9cf458c) and #1249 by c4k3ss, as #3121 by shapeaep and clancy-larp
  b5ee4888a by ka1qux (all GPL-3.0) also run them; the switch is ours.
- `LARP_TILED_GUARD=whole` (`crates/larp-shader/src/ir.rs` `tiled_guard_whole`, `by_hash.rs` `loops_open_of`): the
  final form of larpcity/larp PR #432 by brunofgmag (merge 2fb7dd361, GPL-3.0-or-later): every tiled shadow program keeps
  the whole stall guard (no `LOOPS_OPEN`), with its "parked pairs give codes back" (`unspill_fallback`) and its
  far early-out doc. The `LARP_TILED_SHADOWS=pairs` list moved to `by_hash/tiled_pairs.rs` and checked against
  larpcity/larp PR #2586 by aptenstudio (merge d0522978, GPL-3.0); `crates/larp-shader/tests/tiled_shadows.rs` is
  adapted from #2586's test. The switch is ours. Since 1.3-rc4 `LARP_TILED_SHADOWS` lane pairs are on by default
  (`=0` gives the stripped form), as #2586 ships them.
- larpcity/larp PR #3586 by ExzoTikStyle (head 95a6287, GPL-3.0-or-later): `LARP_RT_TMIN_CLAMP`, the clamped t min
  of ray queries (`crates/larp-shader/src/emit/rayquery.rs` `emit_ray_valid`, `emit_trace_ray_inline` and their
  tests, taken whole). The switch is ours.
- larpcity/larp #1937 by deebsy (merged after v1.2.6-rc.1, 58a733c, GPL-3.0-or-later; places and globals from
  ToLIManl/VIctory-Hydra ecbd78be7): the world LOD scale's hold (`crates/larp-hle/src/settings.rs` `lod_scale_once`,
  `lod_hold`, `lod_say`, `live`; `crates/larp-game/src/hooks.rs` `LodScale`; `apps/larp/src/hooks.rs` `lod_scale`).
  `LARP_LOD_HOLD=0` and the test are ours.

- From dsvk/bandaid (github.com/dsvk/bandaid, commit a0dd1ec, GPL-3.0-or-later; itself a modified larp carrying
  larp-dilih 1.2.3), fitted to larp-dilih, all off by default: `LARP_MESH_WARM` (`crates/larp-gpu/src/pipeline/make/meshwarm.rs`,
  its `warm_mesh`), `LARP_TEX_AHEAD` (`mips.rs` `tex_ahead`),
  `LARP_D3D12_BACKGROUND=0` (`background.rs`; bandaid after Darner's `DARNER_D3D12_BACKGROUND`), `LARP_QOS=high` (`crates/larp-hle/src/runtime.rs`),
  `LARP_ARENA_KEEP` (`pager.rs` `keep_pages`, `Kept`; the test is ours),
  `LARP_VIEW_PASS_AHEAD` (bandaid's `LARP_HEAP_AHEAD`, `heapahead.rs`: `viewpass.rs`, `draw.rs` `State::heap_pass`, `queue.rs`
  `submit_own`), `LARP_TRIM` (`heapfeed.rs` `trim`).

- From larpalpatin/LarpCeption (github.com/larpalpatin/LarpCeption, GPL-3.0; a larp fork by REA on larp v1.1.12 with
  larpcity's v1.2.0-v1.2.3 and ports from other forks), branch `port/larpception`, fitted to larp-dilih, all off by
  default: `LARP_SUBRENDER_LPT` and `LARP_LIGHTING_BOOST` (`apps/larp/src/subrender/lpt.rs`; its `lpt_*` in
  `apps/larp/src/subrender.rs`, c884a22 and 5794626, without its lighting split), `LARP_JOIN_WAKE`
  (`crates/larp-hle/src/joinwake.rs`, 274567a, which REA ported from GimzzyLarp V4; the 60 s count line is ours),
  `LARP_WRITEBACK_SKIP` (`apps/larp/src/heap_events.rs` `written_back`, c884a22), `LARP_HEAPFEED_WAIT=block`
  (`crates/larp-gpu/src/heapfeed/takewait.rs`, after c884a22's `wait_in_flight`), `LARP_VIEW_PASS_PRIORITY`
  (`viewpass.rs` `raised`, after 2a03005's pass thread), `LARP_CORES=spread`
  (`crates/larp-hle/src/modules/spreadcores.rs`, dc1fbbe) and `LARP_BCPACK_BC7=fast`
  (`crates/larp-formats/src/bcpack/bc7_fast.rs`, 9b9beb9, which REA took from larp-xmem-gfx1031). The tests are ours.
  Second batch: `LARP_FAST_HEAP_PASS` and `LARP_HEAP_HELD_SNAP` (`crates/larp-gpu/src/heappass.rs`,
  `crates/larp-gpu/src/host/heapspans.rs`; 53abddc `WatchIndex`, `spans_vec`, `refresh_heap_spans` and f4064c7
  `WatchSlots`, `HeapHeldSet`, `refresh_heap_held`, kept beside our `Picks` maps), and from REA's ports of NoxVI
  (f23fa82): `LARP_TEXHEAP_FAST` (`d3d12ma/shim.cpp` `requirements_of`, `larp_d3d12ma_texture_late`; `texheap.rs`),
  `LARP_SRV_EXACT_OFFSET` (`byteviews.rs` `srv_at_bytes`), `LARP_PLACE_ATOMIC` (`cardmem.rs` `place_counted`; an
  atomic step where LarpCeption moved the count under the look's lock), `LARP_SHADER_FLAGS_EXACT`
  (`larp-shader` `emit/shader.rs` `flags_exact`, the `rovs` use in `bitcode/opt.rs`); and `LARP_RT_NULL_GUARD`
  (`rt.rs` `null_guard`, c884a22).

For 1.3 (branch `port/rain-rt-ultra`):
- KetcappDev's Universal Rain Fix (github.com/KetcappDev/Larp-Universal-Rain-Fix, MIT; #249): the rain fix,
  `LARP_RAIN_FIX` (`apps/larp/src/weather.rs` `rain_tick`, `rain_repairs`; `crates/larp-game/src/hooks.rs`
  `Weather::rain_check`, `WeatherGlobals::weather_types_ptr`): which weather types' presets are dry, the rainy
  kinds and the base types whose presets they take, and the force-weather bytes it checks, from its
  `weather-probe.ps1` (`-Fix`). Ported by meaning into the weather fix's step (no code copied); its season and
  longer-rain options are not ported.
- sov87, PR #248 (RicerBoy/DropItLikeItsHot, on 1.2.4.2; reference github.com/sov87/larp-rt-ultra and its
  `docs/IMPLEMENTATION_GUIDE.md`): the RT quality table's addresses and values (`crates/larp-game/src/hooks.rs`
  `RtClarity`, as in the PR), the Ultra QNaN guard, GI High+ and the clarity modes' values
  (`crates/larp-hle/src/rt_clarity.rs`, after the PR's), `bvh_quality = ultra+`, the three DLSS Ray Reconstruction
  fixes (`crates/larp-gpu/src/rrfixes.rs` and their places in `dlss.rs`, `gbuffer.rs`) and the full pool's warning
  (`rt.rs`); the reason global illumination Ultra is held at High. Ours: every part off unless asked, the checks of
  each address before writing, the restore of only what was changed, `gi_high_plus` apart from the clarity mode.
  Not ported: the launcher's Ultra+ preset and rows, the Transformer preset E default (`LARP_DLSS_RR_PRESET=e`
  has it), the 2 GiB default pool, the G-buffer size guard (#214's by-size list does it), the grown guide outputs
  and the `rt_local_shadows` boot guard (lamp shadows are Medium at least, never 0 at boot).
- sov87, PR #282 (RicerBoy/DropItLikeItsHot, "rt_clarity: upgrade 1.3 PR #248 port to Ultra RT 2.0", head
  350e90bf1, GPL-3.0; reference github.com/sov87/larp-rt-ultra v2.0.0): the `sr_frame_update` and `sr_destroy`
  addresses and entries, the Ultra row's roughness, probe and tile addresses, the active GI tier and upscale switch
  (`crates/larp-game/src/hooks.rs` `RtClarity`), the v2.0 clarity values, GI High+ without the roughness cutoff,
  the full Q3 guard, the decoupled Ultra probes and the tile pointer guard (`crates/larp-hle/src/rt_clarity.rs`),
  and the Ultra-only indirect splits (`crates/larp-gpu/src/indirect.rs` `OVER_Q3`). Ours: the register-keeping
  entry thunks for its two new hooks (its forwarders took four integers and dropped float arguments), the frame's
  put-back under a lock it never waits for and only over the build's own values (one atomic access each), the
  exact-value checks of the later writes, `rr_passthrough` on the breaking list, the tile guard only with the Q3
  group verified, and the tests that nothing is placed or written with nothing asked.
- RT denoiser tuning after sov87's larp-rt-ultra 2.0 (GPL-3.0-or-later), PR #282; presets, auto default and Ultra
  guards as in cuddlyblanket/larp-frontier (GPL-3.0); RR reflection history cap after rickestrickster. For 1.4:
  - cuddlyblanket, larp-frontier (github.com/cuddlyblanket/larp-frontier, GPL-3.0, at d6f82f3, its
    `crates/larp-hle/src/rtultra.rs` and `crates/larp-gpu/src/dlss.rs` `rr_active`): the GI Ultra guard on by
    default (its "fixes, always"), so a player who picks global illumination Ultra gets no 8 x 8 grid; the `max`
    preset's values and its local shadow blend addresses (`RtClarity::ls_blend`), `raw` held to Ray
    Reconstruction, the `auto` rule (raw while Ray Reconstruction runs, else crisp; larp's 1.4 default is crisp,
    the owner's choice, where frontier's is auto). Written anew in `crates/larp-hle/src/rt_clarity.rs` on our
    checked, put-back-only-over-the-build's-own form; `LARP_RT_Q3_NAN_GUARD=0` turns the guard off.
  - rickestrickster, larp v1.3.0-rr-release (GPL-3.0-or-later), by way of larp-frontier: `LARP_RR_RT_BLEND`, the
    opaque reflections' temporal history cap and spatial blur bypass for Ray Reconstruction
    (`crates/larp-shader/src/emit/bitcode/opt.rs` `cap_rt_temporal_resolve`, `bypass_rt_spatial_filter`, copied
    from frontier's; `by_hash.rs` and `shader.rs` as frontier wires them).
- DualSense haptics over Bluetooth (`crates/larp-hle/src/modules/gameinput/bt_haptics.rs`), research only, no
  code copied; the report is written anew from its published description: egormanga (Egor Vorontsov), SAxense
  (https://apps.sdore.me/SAxense, github.com/egormanga/SAxense, MPL-2.0): report 0x32, its packets 0x11 and 0x12,
  3000 Hz signed 8-bit stereo, the CRC seeded with 0xA2, 64 bytes each 10.667 ms. awalol, DS5Dongle
  (github.com/awalol/DS5Dongle, MIT; its audio file MPL-2.0): the 0x11 packet's audio buffer length byte and the
  sequence and counter that rise each report. PadForge (hifihedgehog) notes and vlue-c's measurements there (#314):
  the buffer length's latency, the 48 default, idling after silence, writes as long as Windows' output report.
  hbashton's DS4Windows fork (GPL-3.0) docs: haptics apart from the 0x31 state report on Windows.
- DualSense on larp's own HID reader with SDL3.dll there (`LARP_DS_HID=1`, `playstation.rs` `hid_first`,
  `sdl.rs`): after larpcity/larp, which always drives a DualSense over HID (github.com/larpcity/larp,
  GPL-3.0-or-later; its DualSense work 076ed5ddd, 018661f50, 32fbe2337, bb3ce1de1 is ported from
  lobomfz/VIctory-xmem PR #273, as ours is by way of larp 1.2.0 and larp-frontier, so its output report is the one
  here). No code taken from it in this change. The motors' and haptics' flags left off with the motors still, and
  the first player's light (0x24 at byte 43, flag 0x10), as SDL3's PS5 driver sets them (libsdl-org/SDL
  `SDL_hidapi_ps5.c`, zlib), read for the comparison, no code copied.

For 1.3 (branch `port/nerr-audio`):
- Dan's Nerr fork (github.com/larp-dan/nerr-fork, commit eb8337b "fix: audio crackle when many sounds play at once",
  GPL-3.0-or-later), fitted to larp-dilih's audio and off by default: the audio decoder's worker threads
  (`LARP_APU_WORKERS`; `crates/larp-hle/src/modules/apu/workers.rs`, its batched-commands test), the DSP's convolution
  thread (`LARP_DSP_THREAD`; `crates/larp-hle/src/modules/dsp/thread.rs`), and from larp-dan's `larp-dan-src` 5842903
  and 6f43247 as Dan carries them (the pool after gamingwithhomie's larp PR #763 by DavidDsz) the XMA voice buffer
  pool and the enable rescan (`LARP_XMA_POOL`, `LARP_XMA_RESCAN`; `crates/larp-hle/src/modules/audio/pool.rs`, its
  reuse test). Ours: the switches, the unchanged paths when unset, the queue-full and threaded-reverb tests. Not
  ported: its converter rewrite without per-packet vectors, its hand-over and title-thread cadence counters (the
  minute line's gap counts here cover the latter) and mimalloc (it changed neither the crackle nor the frame times).

For 1.3 (branch `port/nerr-r5`):
- Dan's Nerr fork (github.com/larp-dan/nerr-fork, commit ec2f05e "perf: the index-picked view pass looks up the
  ranges a change meets", GPL-3.0-or-later), as carried in Nerr 4.0 r5 (a community integration of CNF's larp,
  GPL-3.0-or-later), with Nerr's refinement that names a range once when it meets several changes:
  `LARP_WATCH_INDEX`, the ordered index of the heap buffer pass's watched ranges (`crates/larp-gpu/src/draw/watches.rs`
  `Watches`, its two tests taken from there and run with the switch off and on). The switch, the unchanged path when
  it is unset and the test of changes that only touch a range are ours.
For 1.3 (branch `port/pr261`):
- sozialamt, PR #261 (RicerBoy/DropItLikeItsHot, on 1.2.4.2, commit 844a85043): the listed pipelines compiled
  compute first and largest first (`crates/larp-gpu/src/pipeline/make.rs` `listed`), one pipeline worker per logical
  processor and its measurements (`crates/larp-gpu/src/cpus.rs` `Pool::MenuPipelines`), the background tier for
  compute pipelines no run dispatched with (`make.rs` `BACKGROUND`, `background`, `background_makers`), and the
  `larp translate` CSV and processor-time lines (`apps/larp/src/translate.rs`, `LARP_PSO_CSV`). Ours: the extra
  workers only while the game is held at its menu (`active_workers`), the background tier off unless
  `LARP_DEFER_UNUSED_COMPUTE=1` (the PR had it on, `LARP_HOLD_UNUSED_COMPUTE=1` off) with its counts and drop lines,
  and `LARP_DXIL_SALT` for the PR's salted cold-compile bench (the bench's salt was not in the PR).

For 1.3 (branch `port/fork-cpu`), each behind a switch that is off by default (all GPL-3.0-or-later):
- luannzin's port-gellhorn (github.com/luannzin/port-gellhorn), 0.8.4 `44c001c58` "buffer objects send their changed
  pages" and its research entry "Buffer objects' pages read under their own lock" (as of `31e352bb6`), with the same
  idea in molodayamama's larpcity #3900 (head 6c92a28c11): the 256-bit page fingerprint and the changed pages as runs
  copied into their place (`LARP_PAGE_SENDS`; `crates/larp-gpu/src/shadow/pagesend.rs`, `shadow.rs` `page_upload`).
  Ours: the class check (only objects the CPU alone writes), whole sends when most pages changed, the arena's count
  per run, the 5 s counts and the tests.
- DriifterSelf, larpcity #2697 (head 5a96916775): the per-thread direct-mapped caches and 64 sharded maps of the
  recording threads' record cells and shadow views, and the address mix (`LARP_CELL_CACHE`;
  `apps/larp/src/subrender.rs`).
- ExzoTikStyle, larpcity #1447 (merged as 0bc14e6fd): the flight's touch made when first asked (`FlightTouch`), the
  no-flights checks (`flies_above`, `compute_lists_no_flights`) and the declared ranges gathered once by a map
  (`LARP_LAZY_TOUCH`; `crates/larp-gpu/src/host/lazytouch.rs`). Not ported: its `plan_card_order` and fused per-list loops
  (ours has the latter already).
- larping-clanker, larpcity #3740 (head 80b85a3fc6): the pipeline workers held to two in play, here a third tier of
  `active_workers` once the world is in (`LARP_PLAY_COMPILERS`; `crates/larp-gpu/src/pipeline/make.rs`).
- ninjsi, larpcity #2505 (head 4e21fb7cf0): the overlay's panels rasterized on a thread of its own, one job per place
  waiting at most, the present taking the last finished picture (`LARP_OVERLAY_THREAD`;
  `crates/larp-gpu/src/overlay/thread.rs`). Ours: the top panels too, a picture taken only for the panel shown now.
- JiaTonyL33t, larpcity #4396 (head 8afbbacdd6): a remembered writable region kept until its slot is taken, and why
  that is safe (`LARP_REGION_KEEP`; `crates/larp-loader/src/console_insn.rs`).
- callmejaf, larpcity #3135 (merged as 69cb4e3f3): live button prompts, the AVM2 bytecode writer
  (`crates/larp-formats/src/abc.rs`), the sprite copier (`gfx.rs` `Movie::with_sprite_copies`), the served icon movie
  carrying every look (`crates/larp-game/src/prompts.rs` `with_alternates`) and the hook on the UI runtime's class
  lookup (`prompts/hook.rs` `class_lookup`), with their tests (`LARP_PROMPTS_LIVE`, on by default, 1.3.1). Ours: the
  key-cap look is our drawing of the bound keys of the keyboard's situation, the device used last is our own
  (`gameinput/lastused.rs`; its `LastInput` and mouse plumbing not ported).

For 1.3.3 and 1.4 (branches `fix/ports2-132`, `perf/ports-lc-koda`), all GPL-3.0-or-later, read from their sources and ported by hand:
- From larpcity/larp (github.com/larpcity/larp, main to cc87ef841):
  - larpcity/larp #2335 by SteamEngineAmur (merged as 4bb32aacc): the ray-tracing counts buffer in card memory
    outside diagnostics builds (`crates/larp-gpu/src/rt.rs`, `CountsPlace`); larpcity/larp 5ea84561e by aptenstudio:
    the counters compiled as their own `rt-counts` variant that only diagnostics builds load (`apps/larp/build.rs`,
    `crates/larp-gpu/src/shader_replace.rs` `counted_variants`). Ours: `LARP_RT_COUNTS=host`.
  - larpcity/larp #1448 by ExzoTikStyle (580799943): the present's own list sent the short way
    (`crates/larp-gpu/src/host/presentfast.rs`, `LARP_PRESENT_FAST`). Ours: the eligibility check, the sweep, cut and
    touch kept as our submit has them; its retirement-window guards (for code ours does not have) not ported.
  - larpcity/larp #5399 by qwe4559999 (Baichuan; 0605797f0): mip upload buffers retired once and the shown slots
    under one lock (`crates/larp-gpu/src/host/mipretire.rs`, `texevents.rs` `slots_showing_batch`,
    `LARP_MIP_RETIRE_ONCE`), with its tests.
  - larpcity/larp #5646 by modeape (b99238c78): the lock-free hints before `card_dirty` (`crates/larp-gpu/src/shadow.rs`,
    `LARP_CARD_DIRTY_LOCKFREE`; ours: the newest-send mark and the 256th look). Its watch scratch not ported.
  - larpcity/larp #3986 by ZerefDragnee1l (e33e3692b): the staged views' sweep outside the submission lock
    (`crates/larp-gpu/src/descriptor/stage.rs` `sweep_outside`, `LARP_DESC_SWEEP_OUTSIDE`). Its page cursor not
    ported.
- From nerr-kodachrome (kodachromez, github.com/kodachromez/nerr-kodachrome, on Nerr r5):
  - 6823f10 "Menus hand the input back once their own actions are let go": the hand-back and its tests
    (`crates/larp-hle/src/settings/handback.rs`; used by the F10 menu, `settings/menu.rs` `closed_poll`).
  - patch 9 "stable shader cache scope": the cause and the idea of taking the card's IDs from its device path
    (`crates/larp-gpu/src/host/pciids.rs`). Ours: the old hash kept so nobody migrates; no folder adoption.
  - patch 7 (the Reflex sleep left out while frame generation runs, `LARP_REFLEX_FG_NOSLEEP`), patch 6 (pipelines
    that never skip made at the menu, `LARP_MENU_PREMAKE`), patch 5 (the driver's cache opened at the menu,
    `LARP_DRIVER_CACHE_AT_MENU`) and patch 15's 1 MiB geometry chunks (`LARP_GEOMETRY_CHUNK_MB`), each off here.

For 1.3.3 (branch `perf/cpu-ports`), CPU-side ports found in vodka v0.5.0 (skuza-oss, github.com/skuza-oss/vodka,
GPL-3.0-or-later) and Nerr 4.0 r5, each behind a switch that is off by default (all GPL-3.0-or-later; the counts
lines and the switches are ours):
- RodriMora, larpcity #4404 (open; carried in vodka 0208882): the mip handles' send finding a texture's entry by a map
  past 96 textures and recording its copies in barrier waves, and its tests (`LARP_MIPS_SEND_FAST`;
  `crates/larp-gpu/src/host/mipwaves.rs`). Ours: the test that waves keep every texture's states and the copies' order.
- Anon0ne, larpcity #3035 (open; carried in vodka 0208882): the kept mip store's look once a title frame, and its two
  tests (`LARP_MIP_TRIM_FRAME`; `crates/larp-gpu/src/mips.rs` `submission`).
- Dan (larp-dan), Nerr fork commit 1d3ebf0 as carried in Nerr 4.0 r5 (`texevents.rs` `make_ahead`): a mip texture made
  ahead only while `cardmem::may_grow(texheap::BLOCK)` says the card has room (`LARP_TEX_EARLY=guarded`;
  `crates/larp-gpu/src/texearly.rs`). Ours: the check in our `LARP_TEX_EARLY` worker, `=1` left as it was.
- ExzoTikStyle, larpcity #4477 (merged upstream as 25234f619; carried in vodka e29d946): the title's fence wait
  detoured to a spin and `WaitOnAddress`, `fence::set` waking it, the build's entry and comparison offsets and the
  wrapping-comparison test (`LARP_FENCE_WAITONADDRESS`; `apps/larp/src/fencewait.rs`, `crates/larp-gpu/src/fence.rs`).
  Ours: off by default (upstream on), the wake in `fence::set` only with the switch, the minute line.
- skuza-oss, vodka v0.5.0 (abd2817, 15624f2, 45c0aaf): a title texture's host copy read without its lock once made,
  one note of a pipeline per list, and the draw counters sharded per thread with the constant views' counts only where
  a debug line shows them (`LARP_LOCK_TRIMS`; `crates/larp-gpu/src/resource.rs` `hosted`, `draw.rs`,
  `cpuports.rs` `Sharded`). Ours: the host copy kept in a write-once mirror beside the lock rather than in place of it,
  and the pipeline notes through our `LARP_BIND_FAST` path.
- Nerr 4.0 r5 (`pipeline/make.rs` `stalled_tail`, its `LARP_PIPELINE_WAIT=bounded`): the menu's hold released after
  90 s with no pipeline made and 1-16 left, and its test (`LARP_MENU_HOLD_CAP`; `crates/larp-gpu/src/pipeline/make.rs`).
  Ours: the switch name, the 30 s line while the hold is on.
- skuza-oss, vodka v0.5.0 (a89d025, 9ac7af7, 968eb93): the finding that compiler threads below normal priority held
  a list thread in pipeline creation for seconds (vodka backed its throttle out), and the thread stacks at the first
  stall report (`LARP_PIPELINE_WAIT_BOOST`; `crates/larp-gpu/src/pipeline/make/boost.rs`, `stall.rs`). The raise of
  the one worker a title thread waits for is ours.
- skuza-oss, vodka v0.5.0 (8d16ed3, abd2817): the driver cache look skipping each allocation by galloping and binary
  search, the 4 MiB floor before the file-name lookup and the pause every 128 steps (`LARP_DRIVERCACHE_INDEX`;
  `crates/larp-gpu/src/drivercache.rs` `find_indexed`, `allocation_end`). Ours: the test against the region by region
  walk, the look's line; the looks still stop after five as in 1.3.1.
- s3lverd, larpcity #4362 (merged upstream; carried in vodka 0208882): a remembered next-page answer forgotten after
  4096 uses, and its test (`LARP_CONSOLE_INSN_EXPIRE`; `crates/larp-loader/src/console_insn.rs` `Answers`). Ours: off
  by default (the answer lasts until its slot is taken, as before), the minute line.
- cRxw21: switch A/B testing on an 8-core i9 + RTX 3070 Ti that found background shader work running without Windows
  Developer Mode, the recording-order gain in heavy scenes, and the `LARP_JOIN_WAKE` crash (the Developer Mode warning,
  `larp windows-dev-mode` and the launcher's notice, `LARP_D3D_BG_IDLE`, `LARP_SUBRENDER_LPT_MIN_DRAWS`, the
  `LARP_JOIN_WAKE` refusal; 1.4).
- GIMZZY, GimzzyLarp 4.5.2 (`apps/larp/src/subrender_order.rs`, `LARP_RECORD_ORDER`, GPL-3.0-or-later; it credits
  "harp"): the 60-number window and the raised command-chunk reserve (`0x9c3d7ec` set to 1<<20 after the row's call at
  `0x1443c3a45` deals out its shares), and the window's test, fitted to our `LARP_SUBRENDER_LPT`
  (`apps/larp/src/subrender/lpt.rs` `plan`, `row`, `dealt`). Ours: the window inside the top-n and `all` orders, null
  entries kept in place, the task-number check, `LARP_SUBRENDER_LPT_MIN_DRAWS`.

For 1.4 (branch `perf/defer-lists`), deferred multi-threaded command lists (`LARP_DEFER_LISTS=1` and `auto`, off by
default; GPL-3.0-or-later): JonasGMorsch's larpcity/larp PR #3863 as skuza-oss carried and extended it in vodka
(github.com/skuza-oss/vodka a6ec222, with 8d16ed3, 2d1dc51, 9ac7af7 and 225e47f, and v0.5.2 9ce1d88's COM pins),
ported by hand: the list calls written down and made by `larp-list-N` threads, `auto`'s trials and their tests, the
table locks against a global table's rewrite, the batch drain at a submission, the stream memory pools and the pin
test (`crates/larp-gpu/src/list/thin.rs`, `list/thin/adapt.rs`, `list.rs`, `draw.rs` `set_table_noted`,
`tablefill.rs` `will_write`, `descriptor.rs`, `queue.rs`, `apps/larp/src/hooks.rs` `global_table_bound`). Ours: off
by default (vodka on), our shading-rate methods written down, the card marks' phase carried in the stream, the
threads sized by the process's affinity mask and placed as the title's recording threads, the one global-table lock with the switch,
the tests that every written-down call is made with the list's own method and of the order on a list of ours.
Left out: 2d1dc51's draw path that reads a standing table without its lock.
For 1.4 (branch `feat/extra-resolutions-14`):
- IBKR-BouncyBot (PR #349): extra widescreen, 16:10, 32:10 and triple-monitor resolution presets
  (RicerBoy/DropItLikeItsHot PR #349, on 1.3.2, GPL-3.0-or-later): `LARP_EXTRA_RESOLUTIONS`, its seven sizes and the
  F10 list's `with_presets` and test (`crates/larp-hle/src/settings/resolution.rs`, taken nearly as they are). Ours:
  the 32:10 shape named with the switch off too, the switch read as larp-core's `switch::on` reads one, and the
  launcher part written again for the 1.4 launcher (`launcher/Launcher.cs` `ExtraSizes`, `ResolutionSizes`,
  `FurtherOn`, `ExtraResolutions`; `Shell.cs`), with its tests.

For 1.4 (branch `feat/fma-split-14`), from the bandaid larp fork (GPL-3.0; its author is not known to us), fitted to
our translator: `LARP_FMA_SPLIT`, the console's fused f32 multiply-adds (`v_fma_f32`, `v_fmaak_f32`, `v_fmamk_f32`,
`v_fmac_f32`) as a multiply then an add instead of DXIL `FMad`, with their finding that the tiled cascade shadow
program's normal came out wrong under `FMad` on NVIDIA (`crates/larp-shader/src/emit/levers.rs` `fma_split`,
`Lower::fused`; `lower/valu.rs`). Ours: the switch in the shader cache key as theirs, and the test.

For 1.4 (branch `port/zelda-rt-14`), from zeldapkmn/larp-RT (github.com/zeldapkmn/larp-RT, a fork of larpcity/larp,
branch `v1.3.0-patched`, GPL-3.0-or-later), by zeldapkmn, three ray-tracing picture fixes, each behind a switch of
ours, off by default:
- `LARP_GI_ULTRA_REFLECT_FIX` (commit 60d5d4a16): the code rules of the reflections' two temporal resolves and two
  spatial filters at global illumination Ultra and the resolves' LDS sizes (`crates/larp-shader/src/emit/by_hash/
  gi_ultra_reflect.rs`, `lds_bytes.rs`, words and reasoning theirs; `by_hash::lds_bytes` and its two uses in
  `emit/lower.rs`), and their tests (`crates/larp-shader/tests/reflection_cache.rs`, `reflection_filter.rs`, made
  to read the file of their own here). Ours: the switch, the LDS sizes keyed with it.
- `LARP_LAMP_SHADOW_FIX` (commit 60d5d4a16): the local shadows' fixes of the seven shadow atlas replacements (the
  value stored without its square root, one ballot a reservation, the denoisers' mean of nine), made locally as
  `<hash>.compute.lamp.hlsl` from our `.atlas` variants (not in the repository), and their tests
  (`apps/larp/tests/local_shadow_records.rs` and the replacement tests of `tests/shadow_atlas.rs`, joined as
  `crates/larp-shader/tests/lamp_shadow_fix.rs`, made to read the variants). Ours: the switch, the variants'
  loading (`crates/larp-gpu/src/shader_replace.rs`, `apps/larp/build.rs`), our 6-bit clamp kept in the denoisers.
- `LARP_SUN_LEAF_ALPHA` (commits 60d5d4a16 and bb6e5732e): the sun shadows' alpha test (`sun_leaf_alpha.hlsli`)
  and its calls in the twenty sun shadow trace replacements, with bb6e5732e's rule that one-sided see-through
  decals do not shadow from behind; made locally as `<hash>.compute.leaf.hlsl` from our replacements (not in the
  repository). Ours: the switch and the variants' loading.

For 1.4's shader cache and pipelines (Nipeno, from the 1.3.4 work): `LARP_PIPELINES_REASK`
(`crates/larp-gpu/src/pipeline/chunks/reask.rs`), `LARP_CACHE_LISTS_ON_UPDATE` (`pipeline/listkey.rs`,
`make/playstat.rs`), `LARP_HOLD_LARGEST_FIRST` (`make/holdorder.rs`), `LARP_PIPELINES_CAP` (`pipeline/chunks/cap.rs`)
and `LARP_PRECOMPILE_MEMORY_CAP` are ours; the last holds `larp precompile` to the pipeline workers' memory table
(`crate::cpus::memory_cap`, vodka PR #209, credited above).
