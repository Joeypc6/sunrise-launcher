> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

## What and why

Fixes #5275. A client mod could draw a living entity only in a GUI rectangle (`DrawContext::entity`, `GuiCanvas::entity`). The world draw contexts (`BlockEntityDrawContext` for block entity, mob and player submits, and `HandDrawContext`, which extends it) had no entity primitive. So a mob shown inside a block, in a jar or cage, carried in a player's arms (Carry On) or standing as a data center's ghost mob (Hostile Neural Networks) had to draw something else, such as a spawn egg.

This adds `BlockEntityDrawContext::entity(&mut self, entity: &GuiEntity) -> Result<(), GuiEntityError>`, following the contract in the issue. It works like vanilla's `SpawnerRenderer.submitEntityInSpawner`, which submits the spawner's display entity through `EntityRenderDispatcher` under the caller's pose stack:

- The entity's feet are at the pose's origin and it faces `+z`. It is lit by the draw's fixed light (`light()` / `set_light`) at the frame's partial tick, with no hurt flash.
- `GuiEntity::Kind { kind, data }` makes the entity the way the screen draw does: never added to a level, loaded from `data`, and kept by `kind` and `data`. The world draw uses its own per-thread cache, because the screen's cached entities are posed and rescaled for their box.
- `GuiEntity::Existing` draws a client entity as it is this frame, with its position, rotations and hurt flash taken as zero.
- It uses the same route as the GUI and the world: a mod's `register_entity_renderers` renderer in place of the model, otherwise the vanilla model and layers, then the `register_entity_layers` layers. Stock layers draw as in the world (`in_world`), and custom entity model animations do not see `is_in_gui`. Name tag, score, leash, shadow and flames are not drawn.
- The geometry is built at the origin and then posed: positions by the pose, and shading normals by the pose's inverse transpose (`PoseStack.Pose.normal`), keeping each face's cull flag. It goes into the draw's vertices through the entity batch's quad budget.
- Unknown or non-living kinds return `UnknownType`. An unavailable handle returns `NoEntity`. Data naming a different type returns `BadData`. A dragon needs the world frame's additive pass, so the hand, screen and screen-scene destinations return `Unavailable`. A recursive draw of a living type already on the draw stack returns `Nested`. This bounds recursion by type even when a renderer supplies different entity data on each call. The guard is cleared on unwind.
- The world pass tracks additive geometry and nested outline ranges. The review request to remove tracking overhead on frames without posed mod draws remains open.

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

## Latest revision

The branch integrates main, and stock dragon beams use main’s visual clock. If a registered renderer errors or panics, its rollback releases the additive reservations from that draw. The living-entity preview cache is bounded to 256 entries, expires after 5 seconds of real time even while ticks are frozen, and clears on level unload.

The 2026-12-03 review round (head `384ec93ff4eb5edb38c42bd43e0d305a2157ef4f`):
- A posed dragon's work is counted against the draw's room before any geometry is made. Only a dragon made from data has its death time capped, at 200, the server's removal tick. An existing client dragon draws at its real death time.
- Room that an earlier renderer or layer reserved for a dragon's additive quads is not given to a later one in the same draw.
- A posed player's held and head items are drawn once, by the draw's light.
- The posed-draw tracking is off the stock entity path. An optimised timing of 200 unmodded mobs matches base (p50 2911.2 µs against base 2916.4 µs).

## Self-check

Tests and clippy ran on a Linux machine with the 26.3 test resources, at `384ec93ff4eb5edb38c42bd43e0d305a2157ef4f`.

1. Daily rows (`tools/ci/ignored-tests/daily-sunrise-client-gameplay-world-entity-draw.txt`): `cargo test --locked -p sunrise-client-gameplay --lib -- --ignored --exact <3 rows>`
   `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1136 filtered out; finished in 40.89s`
2. `cargo test --locked -p sunrise-client-gameplay --lib -- gui_entity:: native_block_entity_draw:: mob_blocks:: dragon_render entity_culling`
   `test result: ok. 61 passed; 0 failed; 23 ignored; 0 measured; 1055 filtered out; finished in 0.00s`
3. `cargo test --locked -p sunrise-client-lib --lib -- mobs::render::tests`
   `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 1025 filtered out; finished in 0.03s`
4. Clippy on Rust 1.99.1 with `-D warnings` and no allow: clean on `-p sunrise-client-gameplay -p sunrise-sim -p sunrise-mod-vocab --all-targets`, and on `-p sunrise-client-lib --lib --tests`.
5. `git merge-tree --write-tree` against main `3a661fd9ccd103799318ed43dbaaccd02f0fc228` is clean.

Tests (`sunrise-client-gameplay`, module `game::client_side::gui_entity::tests`):
- `a_world_draw_draws_mobs_through_their_renderers_under_the_pose` (daily, child process). It draws a zombie and a cow through their renderers under a block entity draw's pose. It checks that the soles are at the origin and lit by the draw's light, that moving or turning the pose moves the same vertices and turns normals, and that each kind is made once. It also checks the refusals: `UnknownType`, `BadData`, `Nested` and `NoEntity`. Finally it draws the local player through `ctx.entity(&GuiEntity::existing(player))`, bare and then with a sword and a carved pumpkin. At a dim draw light, each item appears exactly once and no vertex is full bright.
- `a_world_draw_draws_the_ender_dragon_with_its_eyes_added` (daily, child process). It checks the dragon's body, eyes and death rays in the additive pass. Data at `i32::MAX` draws like tick 200 (60 rays). An existing client dragon at 205 draws 62 rays, and data at 205 draws 60. At rooms of 1 and need − 1, nothing is made and the additive scratch stays empty. At exactly need, the dragon is drawn whole.
- `a_world_draw_keeps_the_draws_rules_through_a_registered_renderer_and_what_it_nests` (daily, child process). Registered renderers nest a cow under the draw's budget and hand rules. A pig renderer nests the dragon, then the pig's added layer submits a quad at a budget of exactly the dragon and its copies. The layer's quad is refused and the dragon stays whole.
- `a_posed_vertex_moves_and_turns_its_normal_and_keeps_its_cull_flag` and `a_stretched_pose_turns_normals_by_its_inverse_transpose` (unit): the pose transform of positions and normals.
- Regression of the screen path: `a_screen_draws_the_ender_dragon_by_type`, and `sunrise-client`'s `cut_layout::game::client_side::gui_entity::tests::a_screen_draws_a_mob_by_type_once_and_refuses_what_it_cant_draw` (existing dailies).

Performance:
- Optimised build (`fast` profile), entity culling `Synchronous`, 200 unmodded mobs, 9 rounds of 500 frames per build.
- p50/p95 of the entity pass: base `327dedb1be` 2916.4/2975.6 µs, head 2911.2/2968.9 µs.
- The bisect and the cause of an earlier +3.5% are in the review reply.

Not run: a timing for a nesting renderer (the base cannot nest), a GPU or pixel check, the full `pr_ready --quick` block, and Windows.

Tried in game: no.

<!-- codesmith:footer -->
---
<a href="https://dashboardbackend.blacksmith.sh/track/run-proof?expires=1798501311&installation_model_id=451592&pr_number=7237&ref=codesmith_pr_footer&repository=sunrise-org%2Fsunrise&return_to=https%3A%2F%2Fgithub.com%2Fsunrise-org%2Fsunrise%2Fpull%2F7237&variant=show_it_working&signature=e08ed5da5c937b915146d28f047baab6dbf546a2ff176e206ca3dfbd72574ac6"><picture><source media="(prefers-color-scheme: dark)" srcset="https://pr-comments-assets.blacksmith.sh/codesmith/proof-show-it-working-v2-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://pr-comments-assets.blacksmith.sh/codesmith/proof-show-it-working-v2-light.svg"><img alt="Show it working" src="https://pr-comments-assets.blacksmith.sh/codesmith/proof-show-it-working-v2-dark-3x.png" width="140" height="28"></picture></a>
<sup><a href="https://app.blacksmith.sh/sunrise-org/codesmith/sunrise/pr/7237?autoLogin=true&ref=codesmith_pr_footer">Open in [code]smith</a> · Need help on this PR? Tag <code>@codesmith-bot</code> with what you need.</sup>

<!-- codesmith:autofix:disabled -->
<!-- /codesmith:footer -->