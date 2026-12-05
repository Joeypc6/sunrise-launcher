> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

Title: `feature(mod-api): retained text meshes, so a line drawn every frame is laid out once`

## What and why

Fixes #7264

A native mod that draws the same line every frame (a HUD line, a world label, a lyric line that changes every few seconds) paid for the line's whole layout on every draw. That meant style resolution, `bidi::visual` with Arabic joining, and the glyph quads, which come to nine glyphs' worth with an outline. Vanilla lays text out on every draw too (`Font.prepareText`), but there the cost stays inside the game. Here it lands in the mod's frame budget, and the mod had no way to keep anything between frames.

Measured on Windows 11, release build, profiler off, same machine, each line 39 characters, drawn 2,000 times: a local `#[ignore]` timing test appended to `world_text_tests` (not committed). Per-frame on main `1427a62e9c59ac8f4e593d5339b42f83ea16d967` and on this head `0fc30b69fc7272b7826d0cb4a17e5f934b23c8c0`; prepared on this head.

| per draw | GUI, per frame (main / head) | GUI, prepared | world outlined, per frame (main / head) | world outlined, prepared |
|---|---|---|---|---|
| Arabic | 12.85 / 21.96 µs | 0.86 µs | 142.60 / 159.09 µs | 9.12 µs |
| Thai | 9.27 / 9.27 µs | 1.00 µs | 53.76 / 67.38 µs | 10.61 µs |

Preparing a line once: Arabic GUI 48,970 µs (the first prepare of the run, which also rasterises the glyphs), Arabic world 251.5 µs, Thai GUI 127.9 µs, Thai world 130.5 µs. The GUI per-frame path (`GuiCanvas::text`) is untouched by this PR. The world per-frame path (`WorldDrawContext::text`) changed in two small ways: its quad `Vec` is now sized up front, and each vertex's colour passes through the mesh tint, which the per-frame call leaves as `None`. Each cell is a single run, not a median, so the per-frame columns are not a measured regression or gain; the prepared columns are an order of magnitude below either.

<details><summary>The timing test (local, not committed) and how it was run</summary>

Appended to `crates/sunrise-client-gameplay/src/game/modding/world_text_tests.rs` (on main only the part above the `BRANCH ONLY` marker), then:

```
cargo test --locked --release -p sunrise-client-gameplay --lib -- --ignored --nocapture --test-threads=1 game::client_side::world_text_tests::text_timing_
```

```rust
// LOCAL-ONLY timing for sunrise#7264 (retained text). Never commit this.
//
// Append to: crates/sunrise-client-gameplay/src/game/modding/world_text_tests.rs
//   (module game::client_side::world_text_tests; it exists on main and on api/7264-retained-text,
//   and already has ORIGIN, CAMERA, face_south, rows, with_client_game, GameWorldDrawContext,
//   WorldGeometry, Mat4, Vec3, Text, WorldDrawContext and WorldTextOptions in scope).
//
// On main (part 1 only: everything above the BRANCH ONLY marker):
//     >> crates/sunrise-client-gameplay/src/game/modding/world_text_tests.rs
// On the branch (parts 1 and 2: the whole file):
//     >> crates/sunrise-client-gameplay/src/game/modding/world_text_tests.rs
//
// Run (release-like timings need the bench profile or --release; prepared resources come from
// SUNRISE_TEST_RESOURCES, which the build queue's job.sh sets):
//   cargo test --locked --release -p sunrise-client-gameplay --lib -- --ignored --nocapture --test-threads=1 game::client_side::world_text_tests::text_timing_
//
// Output lines start with TEXT_TIMING: microseconds per draw, averaged over TIMING_DRAWS draws
// after TIMING_WARMUP warm-up draws (the glyphs are rasterized during the warm-up). Restore the
// file afterwards with `git checkout -- crates/sunrise-client-gameplay/src/game/modding/world_text_tests.rs`.

const TIMING_ARABIC: &str = "مرحبا بالعالم، هذا سطر من كلمات الأغنية";
const TIMING_THAI: &str = "สวัสดีชาวโลก นี่คือเนื้อเพลงหนึ่งบรรทัด";
const TIMING_WARMUP: u32 = 50;
const TIMING_DRAWS: u32 = 2_000;

fn timing_lines() -> [(&'static str, usize, Text); 2] {
    [("arabic", TIMING_ARABIC), ("thai", TIMING_THAI)]
        .map(|(name, line)| (name, line.chars().count(), Text::literal(line)))
}

/// A name tag's camera-facing scale, rolled a little: posed world text.
fn timing_pose() -> [f32; 12] {
    rows(Mat4::from_rotation_z(0.3) * Mat4::from_scale(Vec3::new(0.025, -0.025, 0.025)))
}

/// The world options: an outlined line centred on the origin.
fn timing_world_options(width: f32) -> WorldTextOptions {
    WorldTextOptions::default()
        .with_outline(0xFF00_0000)
        .with_at([-width / 2.0, 0.0])
}

/// The HUD options: a shadowed line at (8, 8), as `GuiCanvas::text` takes them.
fn timing_hud_options() -> WorldTextOptions {
    WorldTextOptions::default().with_at([8.0, 8.0]).with_shadow()
}

/// Microseconds per call of `draw`, timing only the draw: `reset` runs untimed before each.
fn timing_us<S>(state: &mut S, mut reset: impl FnMut(&mut S), mut draw: impl FnMut(&mut S)) -> f64 {
    for _ in 0..TIMING_WARMUP {
        reset(state);
        draw(state);
    }
    let mut total = std::time::Duration::ZERO;
    for _ in 0..TIMING_DRAWS {
        reset(state);
        let start = std::time::Instant::now();
        draw(state);
        total += start.elapsed();
    }
    total.as_secs_f64() * 1e6 / f64::from(TIMING_DRAWS)
}

fn timing_hud_batch() -> sunrise_client::hud::HudBatch {
    sunrise_client::hud::HudBatch::scratch([854, 480])
}

fn timing_hud_reset(batch: &mut sunrise_client::hud::HudBatch) {
    batch.vertices.clear();
    batch.patches.clear();
    batch.blends.clear();
    batch.inline_profiles.clear();
}

fn timing_world_reset(geometry: &mut WorldGeometry) {
    geometry.reset(CAMERA, Mat4::IDENTITY, [0.5, 0.5]);
}

/// Part 1: today's per-frame path (`GuiCanvas::text` on the HUD, `WorldDrawContext::text` posed
/// in the world). Compiles on main and on the branch.
#[test]
#[ignore = "local timing"]
fn text_timing_per_frame() {
    use mod_api::GuiCanvas;
    with_client_game(|game| {
        face_south(game);
        let game = &*game;
        for (name, chars, text) in timing_lines() {
            let hud = timing_hud_options();
            let mut batch = timing_hud_batch();
            let hud_us = timing_us(&mut batch, timing_hud_reset, |batch| {
                game.draw_gui_canvas(batch, None, &mut |canvas: &mut dyn GuiCanvas| {
                    canvas.text(&text, hud.at, hud.color, hud.shadow)
                })
                .unwrap();
            });
            let width = {
                let mut geometry = WorldGeometry::default();
                GameWorldDrawContext::new(game, &mut geometry).text_width(&text)
            };
            let options = timing_world_options(width);
            let pose = timing_pose();
            let mut geometry = WorldGeometry::default();
            let world_us = timing_us(&mut geometry, timing_world_reset, |geometry| {
                GameWorldDrawContext::new(game, geometry)
                    .text(ORIGIN, pose, &text, options)
                    .unwrap();
            });
            println!(
                "TEXT_TIMING per-frame {name} ({chars} chars): hud {hud_us:.2} us/draw, world outlined {world_us:.2} us/draw"
            );
        }
    });
}

// ---- BRANCH ONLY ----

/// Part 2: the prepared path (`ClientTextClientHost::prepare_text` once, then
/// `GuiCanvas::draw_text_mesh` and `WorldDrawContext::draw_text_mesh` each draw), for the same
/// lines and options. Only on api/7264-retained-text.
#[test]
#[ignore = "local timing"]
fn text_timing_prepared() {
    use mod_api::prelude::ClientTextClientHost as _;
    use mod_api::{ClientHost, GuiCanvas};
    with_client_game(|game| {
        face_south(game);
        let game = &*game;
        let host: &dyn ClientHost = game;
        for (name, chars, text) in timing_lines() {
            let hud = timing_hud_options();
            let start = std::time::Instant::now();
            let hud_mesh = host.prepare_text(&text, hud).unwrap();
            let hud_prepare_us = start.elapsed().as_secs_f64() * 1e6;
            let mut batch = timing_hud_batch();
            let hud_us = timing_us(&mut batch, timing_hud_reset, |batch| {
                game.draw_gui_canvas(batch, None, &mut |canvas: &mut dyn GuiCanvas| {
                    canvas.draw_text_mesh(hud_mesh, u32::MAX)
                })
                .unwrap();
            });
            let width = {
                let mut geometry = WorldGeometry::default();
                GameWorldDrawContext::new(game, &mut geometry).text_width(&text)
            };
            let options = timing_world_options(width);
            let start = std::time::Instant::now();
            let world_mesh = host.prepare_text(&text, options).unwrap();
            let world_prepare_us = start.elapsed().as_secs_f64() * 1e6;
            let pose = timing_pose();
            let mut geometry = WorldGeometry::default();
            let world_us = timing_us(&mut geometry, timing_world_reset, |geometry| {
                GameWorldDrawContext::new(game, geometry)
                    .draw_text_mesh(world_mesh, ORIGIN, pose, u32::MAX)
                    .unwrap();
            });
            println!(
                "TEXT_TIMING prepared {name} ({chars} chars): hud {hud_us:.2} us/draw (prepare {hud_prepare_us:.1} us), world outlined {world_us:.2} us/draw (prepare {world_prepare_us:.1} us)"
            );
            hud_mesh.destroy(game).unwrap();
            world_mesh.destroy(game).unwrap();
        }
    });
}
```

</details>

Per-frame cost of a mesh draw: for a kept mesh, the GUI draw copies the kept quads into the batch. It allocates nothing unless a fade is drawn over an OptiFine CIT glint run (`tint_vertices` collects those runs; with none, `collect` doesn't allocate). The world draw poses the kept quads into one `Vec` sized up front (`Vec::with_capacity(layout.quads() * 4)`), as the per-frame call now does too. A mesh kept as text (obfuscated text, or GUI text with inline objects) is laid out again at each draw and costs what the per-frame call costs.

**Design: (a), a retained handle.** The issue offers (a) a handle or (b) an engine-side cache. (b), a cache keyed by (string, style, font), would sit on the path every vanilla text draw takes. It would need keys built per draw (hashing the styled string each frame) and eviction bookkeeping each frame, and it could still not skip the API-to-engine `Text` conversion each call makes. A cache of glyph quads would also have to be keyed by position, since the GUI path accumulates `x` into its glyph positions. So (b) is not smaller, and it is less effective. (a) touches only the mod path, costs nothing with no mods, and lets the mod skip everything but posing and copying the quads.

- `ClientTextClientHost::prepare_text(text, WorldTextOptions) -> Result<TextMeshRef, TextMeshError>` (`crates/sunrise-mod-vocab/src/host/client_text.rs`). The issue allows it "on `WorldDrawContext` and `GuiCanvas` (or the client host)". It is on the client host, as `prepare_item` and the other client text reads are. The issue's `TextMeshOptions` is "carrying what `WorldTextOptions` and the GUI text calls already take: shadow, outline colour, see-through, background, light". `WorldTextOptions` is exactly that, plus `at`, so it is reused rather than adding a second type with the same fields. The GUI draw uses `at`, `color` and `shadow`, the arguments of `GuiCanvas::text`.
- `GuiCanvas::draw_text_mesh(mesh, argb)` and `WorldDrawContext::draw_text_mesh(mesh, origin, pose, argb)`, with `argb` multiplied into every vertex. With `0xFFFFFFFF`, each draw makes exactly the vertices `GuiCanvas::text` / `WorldDrawContext::text` make for the same text and options, under the same canvas pose or the same world `origin` and `pose`. The GUI mesh is placed by the canvas pose (`scope`), not by a draw-time `at`: the GUI glyph positions accumulate `x` in floating point, so moving a mesh laid out at one place would not be bit-equal to laying it out at another. Both `draw_text_mesh` methods are required trait methods; the vocab's test `WorldDrawContext` double and the built-in controllers mod's test `GuiCanvas` double (`extras/mods/controllers/src/pad_glyph.rs`) implement them.
- `TextMeshRef::destroy(host)`, a handle method as `PreparedItemRef::destroy` is, reached through the hidden `ClientRenderClientBackend::text_mesh_destroy`.
- Lifetime. The issue says "Valid until the next resource reload (then `Err(Stale)` on draw); destroy it when the text changes". Meshes are kept in the same slot store as prepared items: `OwnedSlots`, now shared by both, in `native_instance_groups.rs`. The reload (`world/packs/mod.rs`) clears it next to `prepared_items`. A language change (`load_language`, `interface/options.rs`) clears it too, since a mesh keeps the old language's translations and direction, and vanilla's language switch is a resource reload. Disabling a mod retires its meshes (`side_ops/modapi_modding.rs`). A slot's generation means a destroyed handle is never revived.

  Each mesh also records `Font::epoch()` and goes stale when it changes. That happens when a font option resets the glyph cache, when the cache fills and `begin_frame` resets it, and when a new renderer is built: `build_renderer` resets the font cache (`runtime/loading_window.rs:67`), because the new atlas texture starts without run-time glyphs. `forget_atlas_slots` needs nothing more for meshes, since that reset already makes them stale. Without the epoch check a mesh would point at freed or blank glyph rects.

  A stale draw answers `GuiDrawError::StaleTextMesh` or `DrawError::StaleTextMesh`, and `destroy` answers `TextMeshError::Stale`. The next `prepare_text` releases meshes whose glyphs moved. A mesh is not dropped on world close: nothing in it depends on the world.
- No per-mod cap: prepared items, the model for this lifetime, have none, and no engine policy for per-mod handle caps applies to them.
- `prepare_text` inside a GUI drawing group is refused (`TextMeshError::InDrawGroup`, through the new `Font::drawing`). A refused group forgets the glyphs it rasterized, which would leave a kept mesh naming freed atlas rects.
- What is kept as text instead of quads: text with obfuscated characters (`Font.getGlyph` picks a random glyph each draw; the predicate is now shared with sign text as `font::draws_obfuscated`), and GUI text whose layout adds pictures, blends, inline player profiles or dynamic texture commands (inline objects). These are laid out again at each draw, so obfuscated glyphs still change and player heads are still requested, exactly as the per-frame calls do.

Scope: the issue measures and asks about `GuiCanvas::text` and `WorldDrawContext::text`. Wrapped labels (`GuiCanvas::text_with_word_wrap`), `DrawContext::text` and name tags (`WorldDrawContext::name_tag`) still lay out on every draw. The issue doesn't ask for them, and the rustdoc and the book say so.

Exactly unchanged: the per-frame world path is split, not rewritten. `world_text_quads` is now `world_text_layout(...)` (the HUD-batch layout, moved as it was) plus `WorldTextLayout::emit(pose, ...)` (the posing loop, moved as it was). `native_world_text` is now `check_world_text` + layout + `submit_world_text`, the same statements in the same order, except that the quad `Vec` is now sized up front and each vertex's colour passes through the tint, which the per-frame call leaves as `None`. Block-entity text (`native_draw_text`) still calls `world_text_quads`. Only the mesh draws use the tint. The GUI per-frame path and vanilla text rendering are not touched.

Files:
- Vocab: `client/text_mesh.rs` (new: `TextMeshRef`, `TextMeshError`), `exports/text_mesh.rs`, `host/client_text.rs`, `host/client_render.rs`, `client/gui_canvas.rs`, `client/world_draw.rs`, `host/draw.rs`, `__private.rs` (`built::text_mesh_ref`), and `client/model_instance.rs` (the backend field is now `pub(crate)` so the new handle can reach it; its doc and the routing test cover `text_mesh_destroy`). Change note `changes/retained-text-meshes.toml`.
- `crates/sunrise-client-render`: `font.rs` (`Font::drawing`, `draws_obfuscated`) and `block_entity_render.rs` (`sign_text_animated` calls `draws_obfuscated`).
- `crates/sunrise-client-gameplay`:
  - `modding/native_text_meshes.rs` (new);
  - `modding/native_instance_groups.rs` (the shared `OwnedSlots` store; `PreparedItemStorage` is now `OwnedSlots<PreparedItem>`);
  - `modding/native_block_entity_draw.rs` and `modding/native_custom_geometry.rs` (the split);
  - `host/draw/gui_canvas.rs` (the GUI draw, and `multiply_abgr` widened to `pub(in crate::game)` for the world tint) and `host/draw_client.rs`;
  - `client_side.rs`, `world/packs/mod.rs`, `side_ops/modapi_modding.rs`.
- Book: "Retained text" in `docs/modding/src/how-to/client/hud-drawing.md`.
- Tests: `modding/text_mesh_tests.rs`, five daily tests over the prepared client game. Each runs alone in a fresh child (`run_fresh_cases`, by its exact name), with rows tagged `child-process` in `tools/ci/ignored-tests/daily-sunrise-client-retained-text.txt`:
  - `a_prepared_mesh_draws_the_vertices_the_per_frame_text_draws`: byte-for-byte vertex equality. The lines are Arabic, Thai, Latin, and Latin with bold, italic and underlined spans. World draws cover outline off and on, glowing, see-through, and shadow with backdrop and light, under a rolled name-tag pose. GUI draws cover shadow off and on, under a scaled canvas scope.
  - `a_fade_multiplies_the_alpha_and_moves_nothing`: GUI and world fades, checked against hand-written packed colours for the glyphs, the shadow and the ring. A transparent GUI fade or line draws nothing. A transparent world fade still submits every quad at alpha 0, as `WorldDrawContext::text` has no transparent skip either.
  - `obfuscated_and_inline_object_text_is_laid_out_again_at_each_draw`: obfuscated text is kept as text, and its width, plain glyphs, colours, light and layer match. Its random glyphs' UVs, bearings and count vary, because a random pick may be a space. A player head's GUI form asks the frame for its profile, as the per-frame call does.
  - `a_mesh_is_stale_after_a_resource_reload_and_when_its_glyphs_move`: drives a real `stage_pack` + `apply_staged_pack` reload and checks the mesh is released and stale. It does the same for a translated line after `load_language`. It also covers a glyph-cache reset, and the next prepare releasing a mesh whose glyphs moved.
  - `destroy_disabling_the_mod_and_refusals_retire_or_keep_meshes`: destroy and slot reuse, and disabling the owner through `side_retire_disabled_instance_groups`, the path the game's switches take, so another mod's mesh survives. It also checks `NonFinite` for a non-finite draw origin or pose and for a non-finite `at`, `Text` for metadata `GuiCanvas::text` refuses, and `InDrawGroup`.
- `extras/mods/controllers/src/pad_glyph.rs`: the test `MockCanvas` implements `draw_text_mesh`.

Overlapping PRs: none. Searched open PRs for `7264`, `prepare_text` and `draw_text_mesh`.

## Kind

- [ ] parity: Sunrise now does what vanilla 26.3 does
- [ ] bug: a crash or a breakage
- [ ] perf: faster, or less memory
- [x] feature: something new for players (listed under New in the release notes)
- [ ] extra: Sunrise-only, off by default
- [ ] tooling: tools, CI, tests, harnesses
- [ ] docs

## Layer

Engine: the client mod API (`sunrise-client-gameplay`), with the vocab in `sunrise-mod-vocab` and two font helpers in `sunrise-client-render`. Zero cost with no mods: no per-frame or per-tick work is added. The per-frame GUI text path is untouched; the per-frame world text path does the same work as before behind one extra function boundary, with its quad `Vec` sized up front and a `None` tint check per vertex.

## Vanilla reference

Sunrise-only: vanilla has no retained text. The kept layout is the per-frame one, which follows `Font.prepareText` / `Font.prepare8xTextOutline` / `Font.prepareBackground`, `Font.PreparedTextBuilder` (`markBackground`), `Language.getVisualOrder`, `GuiGraphicsExtractor.text` (it skips a line whose colour has zero alpha) and `Font.getGlyph` (an obfuscated character's random glyph). All of these were checked with `tools/rea_vanilla.py` against the 26.3 client jar. No parity harness covers retained text. The daily `game::client_side::text_mesh_tests::a_prepared_mesh_draws_the_vertices_the_per_frame_text_draws` pins its equality against the per-frame Sunrise paths.

## Self-check

Short check as accepted by the reviewers: the changed tests + clippy on the touched crates, on the full head `0fc30b69fc7272b7826d0cb4a17e5f934b23c8c0`. The full `tools/pr_ready.py --quick` block follows as a comment.

Head `0fc30b69fc7272b7826d0cb4a17e5f934b23c8c0`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d78f9c1b33305c0b75e11c3decd588).

1. New and changed tests: `cargo test --locked --no-fail-fast -p sunrise-controllers -p sunrise-mod-vocab -p sunrise-client-render -p sunrise-client-gameplay --lib -- --include-ignored client::model_instance::tests::instance_group_ref_routes_through_backend_and_refuses_without_one font::tests block_entity_render::tests game::client_side::text_mesh_tests::a_prepared_mesh_draws_the_vertices_the_per_frame_text_draws game::client_side::text_mesh_tests::a_fade_multiplies_the_alpha_and_moves_nothing game::client_side::text_mesh_tests::obfuscated_and_inline_object_text_is_laid_out_again_at_each_draw game::client_side::text_mesh_tests::a_mesh_is_stale_after_a_resource_reload_and_when_its_glyphs_move game::client_side::text_mesh_tests::destroy_disabling_the_mod_and_refusals_retire_or_keep_meshes game::client_side::frame_view_retained_draw_tests game::client_side::world_text_tests game::client_side::world_name_tag_tests game::client_side::native_block_entity_draw::tests client::world_draw::tests:: game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency pad_glyph::tests::` (exit 101):

```
running 80 tests
test game::client_side::native_block_entity_draw::tests::a_carried_submit_refuses_a_nested_one_and_restores_the_pose ... ok
test game::client_side::native_block_entity_draw::tests::a_tint_keeps_its_channels_in_vertex_order ... ok
test game::client_side::frame_view_retained_draw_tests::world_render_view_basis_matches_engine_camera_across_angles_and_roll ... ok
test game::client_side::native_block_entity_draw::tests::a_textured_quad_refuses_non_finite_input_and_the_hand ... ok
test game::client_side::native_block_entity_draw::tests::a_faded_item_leaves_the_item_sheets_and_draws_its_glint_as_a_copy ... ok
test game::client_side::native_block_entity_draw::tests::a_quad_lands_in_its_sprite_lit_and_shaded ... ok
test game::client_side::native_block_entity_draw::tests::a_spinning_part_turns_with_the_animation_clock_and_the_rest_stays ... ok
test game::client_side::native_block_entity_draw::tests::a_model_part_draws_turned_about_its_pivot_and_carries_its_children ... ok
test game::client_side::native_block_entity_draw::tests::a_huge_translation_samples_only_when_the_absolute_cell_fits ... ok
test game::client_side::native_block_entity_draw::tests::a_crowded_first_frame_does_not_keep_its_prefix ... ok
test game::client_side::native_block_entity_draw::tests::a_deferred_model_between_crumbling_draws_splits_the_merged_range ... ok
test game::client_side::native_block_entity_draw::tests::a_turning_quad_is_shaded_where_it_turns_to ... ok
test game::client_side::native_block_entity_draw::tests::an_atlas_quad_answers_whether_it_was_appended ... ok
test game::client_side::native_block_entity_draw::tests::an_overfull_draw_keeps_earlier_entity_vertices_and_offsets ... ok
test game::client_side::native_block_entity_draw::tests::an_unlit_model_skips_its_prepared_copy_shading_and_light ... ok
test game::client_side::native_block_entity_draw::tests::an_unlit_quad_is_unshaded_and_full_bright_until_unlit_false ... ok
test game::client_side::native_block_entity_draw::tests::an_unlit_textured_quad_is_full_bright ... ok
test game::client_side::native_block_entity_draw::tests::crumbling_ends_with_the_block_entity_that_turned_it_on ... ok
test game::client_side::native_block_entity_draw::tests::entity_level_light_samples_the_same_cell_at_two_camera_distances ... ok
test game::client_side::native_block_entity_draw::tests::infinite_bounds_and_frames_without_a_frustum_are_never_culled ... ok
test game::client_side::native_block_entity_draw::tests::kept_crumbling_follows_the_stage_and_the_spin_without_a_new_submit ... ok
test game::client_side::native_block_entity_draw::tests::kept_geometry_is_drawn_again_until_what_it_was_drawn_with_changes ... ok
test game::client_side::native_block_entity_draw::tests::kept_geometry_out_of_view_for_its_ticks_is_swept ... ok
test game::client_side::native_block_entity_draw::tests::kept_spun_model_follows_level_light_without_losing_emission_or_resubmitting ... ok
test game::client_side::native_block_entity_draw::tests::non_finite_quad_submission_leaves_geometry_unchanged ... ok
test game::client_side::native_block_entity_draw::tests::ordinary_native_block_entities_follow_eye_visible_sections ... ok
test game::client_side::native_block_entity_draw::tests::prepared_faces_transform_and_preserve_tint_and_emission ... ok
test game::client_side::native_block_entity_draw::tests::prepared_models_stay_ordered_and_cpu_inside_the_block_span ... ok
test game::client_side::native_block_entity_draw::tests::prepared_route_stays_cpu_for_either_shader_pack ... ok
test game::client_side::native_block_entity_draw::tests::a_tinted_item_fades_in_the_entity_pass_with_its_glint_drawn_after_it ... ok
test game::client_side::frame_view_retained_draw_tests::entity_layer_and_scene_entity_receive_their_view_and_placement ... ok
test game::client_side::frame_view_retained_draw_tests::block_entity_entity_renderer_scene_and_two_view_isolation ... ok
test game::client_side::native_block_entity_draw::tests::textured_quads_name_their_render_type_and_texture ... ok
test game::client_side::native_block_entity_draw::tests::the_pose_stack_turns_about_its_pivot_and_pops_back ... ok
test game::client_side::native_block_entity_draw::tests::unlit_ends_with_the_block_entity_that_turned_it_on ... ok
test game::client_side::native_block_entity_draw::tests::view_distances_are_asked_once_per_mod_block ... ok
test game::client_side::native_block_entity_draw::tests::a_mod_built_cube_face_draws_in_its_sprite ... ok
test game::client_side::native_block_entity_draw::tests::block_draws_resolved_states_and_rejects_unknown_states ... ok
test game::client_side::text_mesh_tests::a_prepared_mesh_draws_the_vertices_the_per_frame_text_draws ... ok
test game::client_side::native_block_entity_draw::tests::block_state_handles_handle_reload_stale_and_restitch ... ok
test game::client_side::native_block_entity_draw::tests::a_pack_shades_batch_and_per_copy_models_with_one_program ... FAILED
test game::client_side::native_block_entity_draw::tests::text_lays_glyphs_out_under_the_pose_in_the_frames_light ... ok
test game::client_side::text_mesh_tests::a_mesh_is_stale_after_a_resource_reload_and_when_its_glyphs_move ... ok
test game::client_side::world_name_tag_tests::a_label_hides_behind_a_wall_unless_it_is_see_through ... FAILED
test game::client_side::text_mesh_tests::obfuscated_and_inline_object_text_is_laid_out_again_at_each_draw ... ok
test game::client_side::native_block_entity_draw::tests::prepared_model_entity_pixels ... FAILED
test game::client_side::text_mesh_tests::destroy_disabling_the_mod_and_refusals_retire_or_keep_meshes ... ok
test game::client_side::world_name_tag_tests::a_see_through_label_is_lit_at_least_2_in_the_world_and_unlit_over_it ... FAILED
test game::client_side::native_block_entity_draw::tests::fractional_text_advance_rounds_up_for_drawing_and_measurement ... ok
test game::client_side::world_name_tag_tests::a_labels_scale_sizes_its_text_and_the_default_is_a_name_tags ... ok
test game::client_side::text_mesh_tests::a_fade_multiplies_the_alpha_and_moves_nothing ... ok
test game::client_side::native_block_entity_draw::tests::resolved_model_draws_and_resource_replacement_invalidates_it ... ok
test game::client_side::world_name_tag_tests::without_see_through_a_label_is_one_translucent_copy_in_the_callers_light ... FAILED
test game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency ... FAILED
test game::client_side::frame_view_retained_draw_tests::prepare_item_and_prepared_item_match_draw_item_and_invalidate ... ok
test game::client_side::native_block_entity_draw::tests::animation_clock_survives_pause_freeze_resume_and_time_updates ... ok
test game::client_side::world_text_tests::a_backdrop_spans_a_pixel_round_the_advance_and_ten_pixels_down ... ok
test game::client_side::world_name_tag_tests::a_render_hook_can_add_labels_to_both_depth_passes ... ok
test game::client_side::world_text_tests::an_outline_rings_each_glyph_in_its_colour_and_a_backdrop_goes_behind ... ok
test game::client_side::native_block_entity_draw::tests::a_textured_quad_of_a_texture_that_is_not_live_or_a_plain_render_type_draws_nothing ... ok
test game::client_side::world_text_tests::posed_text_shows_the_side_it_reads_from_as_a_name_tag_shows_the_camera ... ok
test game::client_side::native_block_entity_draw::tests::prepared_instance_matches_cpu_pixels ... FAILED
test game::client_side::world_name_tag_tests::a_deep_label_renders_and_non_finite_is_refused ... ok
test game::client_side::world_text_tests::posed_text_turns_and_rolls_as_its_pose_says_and_non_finite_is_refused ... ok
test game::client_side::world_text_tests::an_outline_and_a_backdrop_keep_their_depth_order_at_name_tag_distance ... ok
test game::client_side::world_text_tests::glowing_outlined_text_is_full_bright_in_its_rings_and_its_text ... ok
test game::client_side::world_text_tests::a_colour_keeps_its_alpha ... ok
test game::client_side::native_block_entity_draw::tests::atlas_reset_discards_queued_text_uploads ... ok
test game::client_side::world_name_tag_tests::labels_grow_past_initial_quad_hint_and_upload_glyphs ... ok
test game::client_side::world_text_tests::glowing_text_is_full_bright_and_see_through_text_is_unlit_over_everything ... ok
test game::client_side::frame_view_retained_draw_tests::posed_instance_group_draws_under_pose_and_rejects_stale_or_disabled ... ok
test game::client_side::world_text_tests::a_drop_shadow_is_a_quarter_bright_copy_a_pixel_right_and_down_and_none_with_an_outline ... ok
test game::client_side::native_block_entity_draw::tests::a_full_instance_buffer_bakes_the_tail_after_the_cut ... ok
test game::client_side::world_text_tests::see_through_text_keeps_its_backdrop_and_its_outline_over_everything ... ok
test game::client_side::world_name_tag_tests::the_text_background_opacity_sets_the_backdrop_and_the_faded_text ... ok
test game::client_side::native_block_entity_draw::tests::an_unlit_item_draws_the_same_in_the_dark_as_at_full_light ... ok
test game::client_side::world_name_tag_tests::labels_four_times_as_far_are_a_quarter_the_size_on_screen ... ok
test game::client_side::world_name_tag_tests::a_label_keeps_the_name_tag_styles ... ok
test game::client_side::native_block_entity_draw::tests::model_tint_alpha_agrees_on_keep_deferred_and_batch ... FAILED
test game::client_side::native_block_entity_draw::tests::block_state_bindings_cover_weighted_multipart_tinted_special_and_empty_states ... ok
failures:
thread 'game::client_side::native_block_entity_draw::tests::a_pack_shades_batch_and_per_copy_models_with_one_program' (45348) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:4245:65:
thread 'game::client_side::world_name_tag_tests::a_label_hides_behind_a_wall_unless_it_is_see_through' (20924) panicked at crates\sunrise-client-gameplay\src\game\modding\world_name_tag_tests.rs:106:6:
thread 'game::client_side::native_block_entity_draw::tests::prepared_model_entity_pixels' (40648) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:3467:14:
thread 'game::client_side::world_name_tag_tests::a_see_through_label_is_lit_at_least_2_in_the_world_and_unlit_over_it' (23792) panicked at crates\sunrise-client-gameplay\src\game\modding\world_name_tag_tests.rs:106:6:
thread 'game::client_side::world_name_tag_tests::without_see_through_a_label_is_one_translucent_copy_in_the_callers_light' (8880) panicked at crates\sunrise-client-gameplay\src\game\modding\world_name_tag_tests.rs:106:6:
running 1 test
test game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency ... FAILED
failures:
failures:
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1090 filtered out; finished in 18.02s
thread 'game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency' (36888) panicked at third_party\winit\src\platform_impl\windows\event_loop.rs:190:13:
thread 'game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency' (42220) panicked at crates\sunrise-gameplay-common\src\game\test_fixtures.rs:176:13:
thread 'game::client_side::native_block_entity_draw::tests::prepared_instance_matches_cpu_pixels' (28520) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:3674:14:
thread 'game::client_side::native_block_entity_draw::tests::model_tint_alpha_agrees_on_keep_deferred_and_batch' (39096) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:4105:14:
failures:
test result: FAILED. 72 passed; 8 failed; 0 ignored; 0 measured; 1011 filtered out; finished in 581.05s
running 42 tests
test block_entity_render::tests::mix_light_matches_shader ... ok
test block_entity_render::tests::beacon_beam_faces_cull_their_backs ... ok
test block_entity_render::tests::styled_sign_quads_follow_vanilla_glyph_and_effect_bounds ... ok
test block_entity_render::tests::lights_other_than_the_levels_stay_baked ... ok
test block_entity_render::tests::a_face_keeps_its_tint_and_normal_for_the_shader_to_shade ... ok
test block_entity_render::tests::a_glow_draws_the_part_again_at_full_brightness ... ok
test block_entity_render::tests::part_poses_compose_like_model_part ... ok
test block_entity_render::tests::an_inline_dynamic_texture_is_one_quad_naming_its_texture ... ok
test block_entity_render::tests::a_glowing_sign_draws_an_inline_image_once ... ok
test block_entity_render::tests::the_end_portal_cube_is_one_sided ... ok
test block_entity_render::tests::first_line_wraps_on_bytes_without_splitting_a_char ... ok
test block_entity_render::tests::styled_sign_clipping_counts_bold_width_and_preserves_resets ... ok
test block_entity_render::tests::classifies_vanilla_block_names ... ok
test block_entity_render::tests::sign_text_draws_each_glyph_over_its_own_box ... ok
test block_entity_render::tests::sign_text_faces_use_depth_bias_with_or_without_an_outline ... ok
test block_entity_render::tests::a_pack_pot_pattern_is_the_side_of_its_sherd ... ok
test font::tests::glyph_uvs_have_the_native_texel_inset ... ok
test block_entity_render::tests::glowing_sign_text_keeps_its_outline_under_a_lines_own_colors ... ok
test block_entity_render::tests::sign_text_takes_each_lines_own_colors ... ok
test block_entity_render::tests::a_long_colored_line_is_cut_where_it_stops_fitting ... ok
test block_entity_render::tests::cached_sign_text_matches_and_follows_changes ... ok
test font::tests::a_character_without_a_provider_does_not_reset_the_region ... ok
test font::tests::provider_filters_follow_the_font_options ... ok
test font::tests::a_full_glyph_region_recovers_at_the_next_frame ... ok
test font::tests::a_wide_bitmap_glyph_is_drawn ... ok
test font::tests::a_rebuilt_atlas_gets_its_glyphs_again ... ok
test font::tests::a_bitmap_font_with_rows_of_different_lengths_is_refused ... ok
test font::tests::a_bitmap_sheet_outside_font_is_read_from_the_atlas ... ok
test font::tests::a_bitmap_font_with_rows_of_one_length_draws_every_row ... ok
test font::tests::default_font_helpers_measure_and_split_without_overriding_style_font ... ok
test font::tests::unihex_rows_and_widths ... ok
test font::tests::a_section_sign_ending_a_part_still_breaks_the_next ... ok
test font::tests::a_fishy_glyph_is_drawn_and_only_obfuscated_text_falls_through ... ok
test font::tests::styles_pick_their_font_and_unknown_fonts_draw_missing_glyphs ... ok
test font::tests::space_glyphs_with_any_advance_are_kept ... ok
test font::tests::aborted_draw_scopes_restore_font_uploads_and_obfuscation ... ok
test block_entity_render::tests::a_chest_jem_reshapes_the_closed_chest_and_paints_its_texture ... ok
test font::tests::true_type_glyphs_are_rasterized_at_the_provider_size ... ok
test font::tests::server_metrics_preserve_bitmap_true_type_and_unihex_advances ... ok
test font::tests::archive_fonts_keep_lazy_unihex_on_the_open_reload_snapshot ... ok
test block_entity_render::tests::entity_block_particles_and_breaking_use_exported_models ... ok
test block_entity_render::tests::the_decorated_pot_culls_its_back_faces ... ok
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 2567 filtered out; finished in 2.13s
running 5 tests
test pad_glyph::tests::xbox_playstation_and_nintendo_map_every_button_to_its_family_file ... ok
test pad_glyph::tests::letter_mode_shows_the_button_that_plays_each_part ... ok
test pad_glyph::tests::rebinding_an_action_changes_its_glyph ... ok
test pad_glyph::tests::art_widths_match_shipped_textures_and_rectangles_centre_on_text_line ... ok
test pad_glyph::tests::resource_pack_override_wins_over_builtin_package_and_missing_falls_back_to_pill ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 193 filtered out; finished in 0.04s
running 5 tests
test client::world_draw::tests::world_draw_values_are_not_wire_values ... ok
test client::world_draw::tests::render_level_stage_orders_and_capabilities_match_neoforge ... ok
test client::model_instance::tests::instance_group_ref_routes_through_backend_and_refuses_without_one ... ok
test client::world_draw::tests::world_render_view_camera_basis_matches_vanilla_rotation_and_roll ... ok
test client::world_draw::tests::world_geometry_dispatch_skips_unsubscribed_and_disabled_mods ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 601 filtered out; finished in 0.04s
```

2. Touched crates' tests: `cargo test --locked --no-fail-fast -p sunrise-mod-vocab -p sunrise-client-render -p sunrise-client-gameplay -p sunrise-client -p sunrise-controllers --lib` (exit 101):

```
test result: ok. 339 passed; 0 failed; 4517 ignored; 0 measured; 0 filtered out; finished in 30.62s
test result: ok. 795 passed; 0 failed; 298 ignored; 0 measured; 0 filtered out; finished in 97.94s
test glsl_spirv_dump_tests::glsl_spirv_dump_matches_the_committed_fixture ... FAILED
test light_storage_tests::light_reads_follow_vanilla_storage ... FAILED
thread 'glsl_spirv_dump_tests::glsl_spirv_dump_matches_the_committed_fixture' (46296) panicked at crates\sunrise-client-render\src\glsl_spirv_dump_tests.rs:132:26:
thread 'light_storage_tests::light_reads_follow_vanilla_storage' (38408) panicked at crates\sunrise-client-render\src\light_storage_tests.rs:82:5:
test result: FAILED. 2057 passed; 2 failed; 551 ignored; 0 measured; 0 filtered out; finished in 45.67s
test result: ok. 198 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 602 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 1.87s
```

3. `cargo clippy --locked -p sunrise-mod-vocab -p sunrise-client-render -p sunrise-client-gameplay -p sunrise-client -p sunrise-controllers --all-targets -- -D warnings` with Rust 1.99.1, the CI toolchain (exit 101):

```
error: struct `Marker` is never constructed
   --> crates\sunrise-client-gameplay\src\game\modding\native_block_sprites.rs:224:12
error: struct `Source` is never constructed
   --> crates\sunrise-client-gameplay\src\game\modding\native_block_sprites.rs:229:12
error: could not compile `sunrise-client-gameplay` (lib test) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
```

What the red results are, all outside this change:
- Step 1: eight GPU or window tests fail on this Windows machine for the environment alone: seven are `expect` sites (`world_name_tag_tests.rs:106`, `native_block_entity_draw.rs:3467`, `:3674`, `:4105`, `:4245`) that unwrap the pixel fixture's `no software Vulkan adapter` error, and `world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency` refuses a winit event loop off the main thread. The same eight fail the same way on main `1427a62e9c59ac8f4e593d5339b42f83ea16d967`, run here with the same command:

Head `1427a62e9c59ac8f4e593d5339b42f83ea16d967`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d78f9c1b33305c0b75e11c3decd588).

`cargo test --locked --no-fail-fast -p sunrise-client-gameplay --lib -- --include-ignored --exact game::client_side::native_block_entity_draw::tests::a_pack_shades_batch_and_per_copy_models_with_one_program game::client_side::native_block_entity_draw::tests::model_tint_alpha_agrees_on_keep_deferred_and_batch game::client_side::native_block_entity_draw::tests::prepared_instance_matches_cpu_pixels game::client_side::native_block_entity_draw::tests::prepared_model_entity_pixels game::client_side::world_name_tag_tests::a_label_hides_behind_a_wall_unless_it_is_see_through game::client_side::world_name_tag_tests::a_see_through_label_is_lit_at_least_2_in_the_world_and_unlit_over_it game::client_side::world_name_tag_tests::without_see_through_a_label_is_one_translucent_copy_in_the_callers_light game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency ` (exit 101):

```
running 8 tests
test game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency ... FAILED
test game::client_side::world_name_tag_tests::a_see_through_label_is_lit_at_least_2_in_the_world_and_unlit_over_it ... FAILED
test game::client_side::world_name_tag_tests::without_see_through_a_label_is_one_translucent_copy_in_the_callers_light ... FAILED
test game::client_side::world_name_tag_tests::a_label_hides_behind_a_wall_unless_it_is_see_through ... FAILED
test game::client_side::native_block_entity_draw::tests::a_pack_shades_batch_and_per_copy_models_with_one_program ... FAILED
test game::client_side::native_block_entity_draw::tests::prepared_instance_matches_cpu_pixels ... FAILED
test game::client_side::native_block_entity_draw::tests::prepared_model_entity_pixels ... FAILED
test game::client_side::native_block_entity_draw::tests::model_tint_alpha_agrees_on_keep_deferred_and_batch ... FAILED
failures:
running 1 test
test game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency ... FAILED
failures:
failures:
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1085 filtered out; finished in 20.50s
thread 'game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency' (31664) panicked at third_party\winit\src\platform_impl\windows\event_loop.rs:190:13:
thread 'game::client_side::world_text_frame_tests::a_packs_text_draws_world_text_with_and_without_improved_transparency' (45900) panicked at crates\sunrise-gameplay-common\src\game\test_fixtures.rs:176:13:
thread 'game::client_side::world_name_tag_tests::a_see_through_label_is_lit_at_least_2_in_the_world_and_unlit_over_it' (47636) panicked at crates\sunrise-client-gameplay\src\game\modding\world_name_tag_tests.rs:106:6:
thread 'game::client_side::world_name_tag_tests::without_see_through_a_label_is_one_translucent_copy_in_the_callers_light' (9336) panicked at crates\sunrise-client-gameplay\src\game\modding\world_name_tag_tests.rs:106:6:
thread 'game::client_side::world_name_tag_tests::a_label_hides_behind_a_wall_unless_it_is_see_through' (38648) panicked at crates\sunrise-client-gameplay\src\game\modding\world_name_tag_tests.rs:106:6:
thread 'game::client_side::native_block_entity_draw::tests::a_pack_shades_batch_and_per_copy_models_with_one_program' (25356) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:4201:65:
thread 'game::client_side::native_block_entity_draw::tests::prepared_instance_matches_cpu_pixels' (34128) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:3630:14:
thread 'game::client_side::native_block_entity_draw::tests::prepared_model_entity_pixels' (45420) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:3423:14:
thread 'game::client_side::native_block_entity_draw::tests::model_tint_alpha_agrees_on_keep_deferred_and_batch' (44456) panicked at crates\sunrise-client-gameplay\src\game\modding\native_block_entity_draw.rs:4061:14:
failures:
test result: FAILED. 0 passed; 8 failed; 0 ignored; 0 measured; 1078 filtered out; finished in 79.64s
```

  Every test this PR adds or changes passes, including the five `text_mesh_tests` dailies (each in its own child process) and `pad_glyph::tests` in `sunrise-controllers`.
- Step 2: `sunrise-client-render`'s `glsl_spirv_dump_matches_the_committed_fixture` and `light_reads_follow_vanilla_storage` are known Windows-only failures in unchanged code: this PR changes neither test nor the code they cover (`font.rs` and `block_entity_render.rs` gain only the shared obfuscation predicate and `Font::drawing`). The same two fail the same way in every Windows run off main on this machine; a run of just those two on main `1427a62e9c59ac8f4e593d5339b42f83ea16d967` follows in a comment.
- Step 3: clippy stops only on main's own test code in `sunrise-client-gameplay` (`native_block_sprites.rs`'s unused `Marker`/`Source` fixture), tracked in #7096; everything this PR changes passed clippy.

Tried in game: no: covered by the vertex-equality dailies
