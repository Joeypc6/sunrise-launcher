> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Behaviour change**: yes. Content mods can give their world fluids a submerged first-person overlay and camera fog. This round adds the sleeping-camera gate to that overlay. Vanilla output does not change.

**Head**: `a64aef7b2b52b5536a1ee852b2d9ca9a36913496`

This round merges current main (`80f09fa79b1d4506af2b4d9f6c1f9b923df0a9f6`). The PR no longer compiled against main, and the merge fixes that. `set_trackers_for_test` now builds main's `SmallCopyVec` (`crates/sunrise-world/src/entity_fluid.rs:279`). The launcher mirror hashes were regenerated after the merge.

## Status of each prior blocker

1. **Sleeping camera: fixed.** The mod overlay is now skipped while the camera entity sleeps (`crates/sunrise-client-gameplay/src/game/interface/render_tick.rs:379`, `ResolvedCameraEntity::is_sleeping`).
   - The check runs only after a mod-fluid eye sample with a packed overlay is found, so other frames do no extra work.
   - Test: `the_eye_in_a_mod_fluid_draws_its_overlay_from_the_tick_sample` (`crates/sunrise-client-gameplay/src/game/interface/block_screen_effect_draw_tests.rs:1143`, sleep step `:1217-1236`). It draws the overlay from a positive sample. It then puts the player in bed with the sample unchanged, and checks that the sample still has the eye in oil and that no overlay is drawn. Then the player gets up and the overlay is drawn again. Without the gate, the test fails at "asleep".
   - Gap: the test sets the state the `SLEEPING_POS_ID` handler leaves (bed, position, pitch) directly. For the player's own entity, that handler needs a remote session, so it is not driven here.
2. **Decode budget on the decoded bytes: fixed.**
   - `fluid_overlay` (`crates/sunrise-client-render/src/hud/atlas_pack.rs:659`) reads each overlay file once (`:665`). Because there is a single read, the old race is gone by design: no second read exists for a replaced file to land in.
   - `decode_bytes_admitted` (`crates/sunrise-client-render/src/hud/image.rs:137`) checks the atlas size and the remaining budget against the width and height that the decoder reads from those bytes. It does this before it allocates a pixel buffer.
   - The budget is charged with the RGBA texels actually kept (`atlas_pack.rs:644`).
   - Test: the direct-gate assertions in `the_decode_gate_sees_the_size_of_the_bytes_it_decodes` (`atlas_pack.rs:1107`). The gate is called once, with the size of the bytes it decodes. A refusal returns the gate's own error. The loader half of that test checks admission and refusal against the budget. It would also pass with the old two-read code, so it does not witness the race.
3. **No extra world read for vanilla fluids or overlay-only looks: fixed.**
   - `FluidCameras::has_fog` (`crates/sunrise-client-render/src/fluid_models.rs:284`) is computed when the looks are resolved. `camera_block_sample` (`render_tick.rs:334`) gives `frame_fog` a sample only while a look sets fog.
   - With a sample, `fog_type`'s own read of the camera block records the raw state, before any viewpoint substitution (`crates/sunrise-client-gameplay/src/game/interface/fov.rs:194`, `:201`). `camera_mod_fluid` (`crates/sunrise-client-render/src/fog.rs:195`) uses that state. Water, lava, air and stone read no other block. A mod fluid reads only the block above, for its height. Only the camera block is recorded, so the near-plane lava and powder-snow points remain a separate test.
   - What drives what:
     - The daily `a_camera_in_a_mod_fluid_takes_its_fog_before_the_fog_hooks` (`block_screen_effect_draw_tests.rs:1325-1333`, `:1379`) checks four things. There is no sample without a look, and none with an overlay-only look. With a fog look there is a sample, and the real `camera_fog_type_sampled` call fills it with the raw oil state. It fails if the `has_fog` gate or the recording in `fov.rs` is removed.
     - `fog::tests::the_mod_fluid_test_reuses_the_camera_blocks_raw_sample` (`fog.rs:1076`) counts the reads of `camera_mod_fluid`, given samples recorded by hand. It finds zero reads for water, lava, air and stone, and one read (the block above) for a mod fluid. It also checks that an empty sample reads the camera block once.
     - The water and overlay-only fog-equality checks in the daily guard results only. They would also pass on the previous code.
   - There is no frame-level read count or frame profile.
4. **Atlas fallback witness: restored.** `fluid_overlays_that_overflow_the_atlas_together_are_left_out` (`crates/sunrise-client-render/src/hud/tests/atlas.rs:2295`) uses two 1100 x 1450 overlays: 3,190,000 texels, within the 8,388,608 budget.
   - Each packs alone, whole, over the same base atlas, and its corner texel is checked.
   - Alone, an overlay shares its shelf with the 2048 x 1024 on-screen-keyboard text slot. With two, that slot needs its own shelf, and the atlas no longer fits 4096 with the glyph rows.
   - So both looks lose their overlay, both sprites are absent, and `block/test_big` keeps its 64 x 64 texels.
   - It takes 5.8 s in a Linux debug build: three GUI atlas builds at the 4096 limit. That is over the two-second rule, so it is now `#[ignore = "daily"]`, with a row in `tools/ci/ignored-tests/daily-sunrise-client-render-mod-fluid-camera.txt`.

## Rollup fixes

- `tools/test_areas.toml:423-424` and `:437-438`: the render area now has the paths and cargo filters for `block_screen_effect_draw_tests::` and `client_reload::texture_atlases::tests::`. Its daily run therefore selects all three cases.
- `block_screen_effect_draw_tests.rs:152`: the stale packed-alpha comment and the guard are gone. The water arm is back to the base text.
- PR body: the eye-sample reference is corrected to `EntityFluidInteraction.update`. It uses `getEyeY()` and compares inclusively against `FluidState.getHeightForCamera`, summed in double precision. This is distinct from the strict camera-fog comparison.
- `content::tests::fluids_declare_what_a_camera_inside_them_sees` (`crates/sunrise-mod-package/src/content.rs:5205`) is fixed:
  - Its `1e39` case already failed at `cb9fc75`; the merge did not cause it. `sunrise-mod-package` enables serde_json's `float_roundtrip` itself, and with that feature serde_json 1.0.151 parses an f32 field in single precision and refuses `1e39` as "number out of range". The earlier claim that `cargo test -p sunrise-mod-package --lib content` passed could not have included this case.
  - The test now asserts that exact refusal (`:5267-5272`).
  - New direct `FluidCamera::check` cases with infinity and NaN (`:5274-5286`) keep the finiteness check covered. JSON cannot reach it.

## Follow-ups

- The stock water overlay has the same gap as blocker 1: it is not skipped for a sleeping camera entity. Fixing it changes the vanilla path, which is a separate concern from this PR.
- Your earlier follow-ups are unchanged: exact corner positions, dynamic callbacks, and the `FluidLook` literal and `Eq` consumers.

## Verification and gaps

All results below are at `a64aef7b2b52b5536a1ee852b2d9ca9a36913496` with a clean tree, on Linux x86_64 with Rust 1.99.1 and the 26.3 test resources:

- `cargo test -p sunrise-world --lib entity_fluid`: `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 980 filtered out`
- `cargo test -p sunrise-mod-package --lib content`: `test result: ok. 110 passed; 0 failed; 0 ignored; 0 measured; 131 filtered out`
- `cargo test -p sunrise-mod-package --test content_golden -- --ignored`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 3.38s`
- `cargo test -p sunrise-client-render --lib -- fog:: fluid decode atlas_pack::`: `test result: ok. 68 passed; 0 failed; 3 ignored; 0 measured; 2529 filtered out`
- The atlas witness, `cargo test -p sunrise-client-render --lib -- --ignored --exact hud::tests::atlas::fluid_overlays_that_overflow_the_atlas_together_are_left_out`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2599 filtered out; finished in 5.80s`
- `cargo test -p sunrise-client-gameplay --lib -- game::client_side::block_screen_effect_draw_tests:: game::client_side::client_reload::texture_atlases::tests::`: `test result: ok. 17 passed; 0 failed; 15 ignored; 0 measured; 1124 filtered out`
- The fog daily, `a_camera_in_a_mod_fluid_takes_its_fog_before_the_fog_hooks` (`--ignored --exact`): `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1155 filtered out; finished in 50.89s`
- The eye daily, `the_eye_in_a_mod_fluid_draws_its_overlay_from_the_tick_sample`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1155 filtered out; finished in 19.30s`
- The restitch daily, `the_gui_atlas_keeps_its_loads_fluid_camera_looks_when_it_restitches`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1155 filtered out`
- The bucket daily, `cut_layout::game::server_side::world_fluids_tests::a_tank_only_fluid_with_a_bucket_plays_its_fill_sound_at_the_commit` (`-p sunrise-client`): `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4940 filtered out; finished in 47.22s`
- `cargo clippy --keep-going -p sunrise-world -p sunrise-mod-package -p sunrise-client-render -p sunrise-client-gameplay -p sunrise-client --all-targets -- -D warnings`: exit 0, no warnings.
- `python3 -m unittest tests.test_compute_fog_color_hook`: `Ran 1 test`, `OK`.
- `python3 tools/ci/check_launcher_mirrors.py`: `Launcher mirror check passed: 14 mirrored crates`.
- `python3 tools/ci/check_ignored_test_rows.py`: `7723 daily rows, 7722 #[ignore = "daily"] functions, 7921 ignored tests; 0 problems`.

Also run on Windows, at the previous head `7987cd82f4690a97054b3b1b4d13493df5440cd6`: `python3 -m unittest tests.test_test_areas` (22 tests, OK). `tools/test_areas.toml` has not changed since.

Not run:
- the full workspace test suite;
- Windows;
- the parity harnesses;
- an in-game check;
- a before-and-after frame measurement.

No decompiled 26.3 client was available locally. The sleep gate follows the `LevelExtractor.extractPlayerState` and `ScreenEffectRenderer.submit` checks your review cites.
