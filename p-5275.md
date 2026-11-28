> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

## What and why

Fixes #5275. A client mod could draw a living entity only in a GUI rectangle (`DrawContext::entity`, `GuiCanvas::entity`). The world draw contexts (`BlockEntityDrawContext` for block entity, mob and player submits, and `HandDrawContext`, which extends it) had no entity primitive. So a mob shown inside a block, in a jar or cage, carried in a player's arms (Carry On) or standing as a data center's ghost mob (Hostile Neural Networks) had to draw something else, such as a spawn egg.

This adds `BlockEntityDrawContext::entity(&mut self, entity: &GuiEntity) -> Result<(), GuiEntityError>`, following the contract in the issue. It works like vanilla's `SpawnerRenderer.submitEntityInSpawner`, which submits the spawner's display entity through `EntityRenderDispatcher` under the caller's pose stack:

- The entity's feet are at the pose's origin and it faces `+z`. It is lit by the draw's fixed light (`light()` / `set_light`) at the frame's partial tick, with no hurt flash.
- `GuiEntity::Kind { kind, data }` makes the entity the way the screen draw does: never added to a level, loaded from `data`, and kept by `kind` and `data`. The world draw uses its own per-thread cache, because the screen's cached entities are posed and rescaled for their box.
- `GuiEntity::Existing` draws a client entity as it is this frame, with its position, rotations and hurt flash taken as zero.
- It uses the same route as the GUI and the world: a mod's `register_entity_renderers` renderer in place of the model, otherwise the vanilla model and layers, then the `register_entity_layers` layers. Stock layers draw as in the world (`in_world`), and custom entity model animations do not see `is_in_gui`. Name tag, score, leash, shadow and flames are not drawn.
- The geometry is built at the origin and then posed: positions by the pose, and shading normals by the pose's inverse transpose (`PoseStack.Pose.normal`), keeping each face's cull flag. It goes into the draw's vertices through the entity batch's quad budget.
- Refusals: an unknown or non-living type is `UnknownType`. The ender dragon is refused too, because it draws outside the living renderers with its own additive eye and ray pass: `UnknownType` by kind, `NoEntity` by handle. Data naming another type is `BadData`, and a stale handle is `NoEntity`. A new `GuiEntityError::Nested` is returned for a call from inside a renderer or layer that an entity draw dispatched. That limits nesting to one level, so input a mod controls cannot recurse without end (the same rule as `BlockEntityDrawRefusal::Nested`). The flag is cleared on unwind. The trait default returns `Unavailable`, so a mod's input never panics.
- Nothing is made, allocated or drawn unless a mod calls it. There is no per-tick or per-frame work and no new hook.

Files:
- `crates/sunrise-mod-vocab/src/host/draw.rs`: the trait method and its rustdoc.
- `crates/sunrise-mod-vocab/src/client/gui_entity.rs`: `GuiEntityError::Nested` and its `Display` text.
- `crates/sunrise-client-gameplay/src/game/interface/gui_entity.rs`: `native_draw_world_entity`. The screen's `gui_entity_geometry_at` body is now `entity_geometry`, which takes the light and whether the entity is drawn in the world, so the screen keeps `FULL_BRIGHT` and `is_in_gui` unchanged.
- `crates/sunrise-client-gameplay/src/game/host/draw_client.rs`: the `GameBlockEntityDrawContext` forwarder. It also covers `HandDrawContext`, which is the same type.
- Change note `crates/sunrise-mod-vocab/changes/block-entity-draw-context-entity.toml`; book section "Living entities in a block or a hand" in `docs/modding/src/how-to/client/model-drawing.md`; daily row `tools/ci/ignored-tests/daily-sunrise-client-gameplay-world-entity-draw.txt`.

Out of scope, as the issue says: posing the drawn entity's model (#5078) and custom submit nodes (#1162).

## Kind

- [x] feature: something new for mods (Mod API)

## Layer

Mod API (`sunrise-mod-vocab`), with the client implementation in `sunrise-client-gameplay`. No new host route, hook or dependency.

## Vanilla reference

- Minecraft 26.3 `SpawnerRenderer.submitEntityInSpawner` (used by `SpawnerRenderer` and `TrialSpawnerRenderer`), `EntityRenderDispatcher.extractEntity` / `submit`, `LivingEntityRenderer` (`180 - yBodyRot`, so a body yaw of 0 faces `+z`), `PoseStack.Pose.normal`.
- NeoForge mods that do the same from a block entity renderer, a render layer or `RenderLevelStageEvent`. Use case: Carry On `CarriedObjectRender.drawEntity`, and Hostile Neural Networks' Data Center ghost mobs.

## Self-check

Short check as accepted by the reviewers: changed tests + clippy on the touched crates; the full `pr_ready --quick` block follows as a comment.

Head `0c4af43b9a16baa05bed0f32ecce668a2686d9e0`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d).

1. New and changed tests: `cargo test --locked --no-fail-fast -p sunrise-client-gameplay -p sunrise-client --lib -- --include-ignored game::client_side::gui_entity::tests::a_posed_vertex_moves_and_turns_its_normal_and_keeps_its_cull_flag game::client_side::gui_entity::tests::a_stretched_pose_turns_normals_by_its_inverse_transpose game::client_side::gui_entity::tests::the_nested_draw_flag_clears_when_the_draw_ends_or_unwinds game::client_side::gui_entity::tests::a_world_draw_draws_mobs_through_their_renderers_under_the_pose game::client_side::gui_entity::tests::a_screen_draws_the_ender_dragon_by_type cut_layout::game::client_side::gui_entity::tests::a_screen_draws_a_mob_by_type_once_and_refuses_what_it_cant_draw` (exit 0):

```
running 1 test
test cut_layout::game::client_side::gui_entity::tests::a_screen_draws_a_mob_by_type_once_and_refuses_what_it_cant_draw ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4846 filtered out; finished in 24.72s
running 5 tests
test game::client_side::gui_entity::tests::a_posed_vertex_moves_and_turns_its_normal_and_keeps_its_cull_flag ... ok
test game::client_side::gui_entity::tests::a_stretched_pose_turns_normals_by_its_inverse_transpose ... ok
test game::client_side::gui_entity::tests::the_nested_draw_flag_clears_when_the_draw_ends_or_unwinds ... ok
test game::client_side::gui_entity::tests::a_world_draw_draws_mobs_through_their_renderers_under_the_pose ... ok
test game::client_side::gui_entity::tests::a_screen_draws_the_ender_dragon_by_type ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1116 filtered out; finished in 15.22s
```

2. Touched crates' tests: `cargo test --locked --no-fail-fast  -p sunrise-mod-vocab -p sunrise-client-gameplay  --lib` (exit 0):

```
test result: ok. 813 passed; 0 failed; 281 ignored; 0 measured; 0 filtered out; finished in 4.90s
test result: ok. 553 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 0.95s
```

3. `cargo clippy --locked -p sunrise-mod-vocab -p sunrise-client-gameplay --all-targets -- -D warnings` with Rust 1.99.1, the CI toolchain (exit 101):

```
error: struct `Marker` is never constructed
   --> crates\sunrise-client-gameplay\src\game\modding\native_block_sprites.rs:224:12
error: struct `Source` is never constructed
   --> crates\sunrise-client-gameplay\src\game\modding\native_block_sprites.rs:229:12
error: could not compile `sunrise-client-gameplay` (lib test) due to 2 previous errors
```

Step 3 stops only on main's own test code in `sunrise-client-gameplay` (`native_block_sprites.rs`'s unused `Marker`/`Source` fixture), tracked in #7096; everything this PR changes passed clippy.

- New tests in `sunrise-client-gameplay`, module `game::client_side::gui_entity::tests`:
  - `a_posed_vertex_moves_and_turns_its_normal_and_keeps_its_cull_flag` (unit): a quarter turn about +y takes the position and the normal +x to -z; UV, colour and cull flag stay.
  - `a_stretched_pose_turns_normals_by_its_inverse_transpose` (unit): a non-uniform scale turns normals by the inverse transpose; a flat vertex keeps no normal; a zero scale gives no non-finite normal.
  - `the_nested_draw_flag_clears_when_the_draw_ends_or_unwinds` (unit): the one-level guard is cleared after a draw and after a panicking renderer.
  - `a_world_draw_draws_mobs_through_their_renderers_under_the_pose` (daily, prepared data through `crate::prepared_test_root::prepared_root`, row added). It draws a zombie and a cow through their renderers into a `BlockEntityDraw`'s recorded vertices and checks the following. Soles are at the origin, at the draw's light. A moved pose moves the same vertices. The cow faces +z, and a half turn turns it and its normals. Each kind is made once. `minecraft:item`, the dragon and an unknown id are `UnknownType`, mislabelled data is `BadData`, a call inside an entity draw is `Nested`, and none of them draws anything. A client zombie spawned at (100.5, 64, -40.5) draws at the pose, and after removal it is `NoEntity`.
- Regression of the refactored screen path: `game::client_side::gui_entity::tests::a_screen_draws_the_ender_dragon_by_type` and `sunrise-client` `cut_layout::game::client_side::gui_entity::tests::a_screen_draws_a_mob_by_type_once_and_refuses_what_it_cant_draw` (existing daily tests).
- Python checks run here without a build: `tests.test_mod_api_boundary`, `tests.test_recursive_wire`, `tests.test_mod_api_struct_kinds` (35 tests, OK), `tools/hotspots/check_lists.py`, `tools/hotspots/check_stand_ins.py`, `tools/ci/check_ignored_test_rows.py` (0 problems). `rustfmt --edition 2024` ran on every changed .rs file.

Tried in game: no.
