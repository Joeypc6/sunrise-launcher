> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

## What and why

Part of #5275. Depends on the base PR (branch `api/5275-world-draw-living-entity`, which adds `BlockEntityDrawContext::entity`). This PR is stacked on it. Review and merge it after the base PR.

The base PR refuses the ender dragon: `UnknownType` by kind, `NoEntity` by handle. The dragon draws outside the living renderers, its eyes and death rays go through additive passes of their own, and a block entity draw has only one vertex list. Hostile Neural Networks' Data Center shows a ghost for every data model, the dragon's included, so the dragon has to draw through the same call.

With this PR, `entity` draws the dragon the way vanilla's `EnderDragonRenderer.submit` does when `SpawnerRenderer.submitEntityInSpawner` (or a mod) hands it to the dispatcher:

- **Pose.** `yRot` is 0, so the head points to `-z`, the opposite of a living mob at body yaw 0 (`EnderDragonRenderer` turns by `-yRot`; living renderers turn by `180 - yBodyRot`). `DragonPhase` in `GuiEntity::Kind` data gives the sitting or flying neck, as the screen draw does. A saved position is ignored.
- **Body.** It is drawn through the dragon model under the draw's pose and fixed light, with no hurt flash. While the dragon dies it dissolves (`entityCutoutDissolve` with `dragon_exploding` as the mask, `ARGB.white(1 - deathTime / 200)`).
- **Eyes.** `RenderTypes.eyes`: full bright and tagged `OIT_ENTITY`, as the world dragon's are. They go in the frame's additive stream, after the entities.
- **Death rays.** `RenderTypes.dragonRays` appear only while the dragon is dying, also in the additive stream. A still `Kind` dragon is dying only when its data has a `DragonDeathTime`, read like `EnderDragon.readAdditionalSaveData`. Then `deathTime = dragonDeathTime + partialTick`, as in `extractRenderState`. A `GuiEntity::Existing` dragon uses its live death time. Its part handles are still `NoEntity`.

### How the second (additive) pass is submitted

A draw's vertices are placed after it submits: block entity origins, `spin` turns, prepared-copy splices and the kept cache all change them. So the additive quads can't be sent to the frame's additive stream at submit time. Instead they travel in the draw's vertex list, tagged with a new `Vertex::layer` bit, `ADDITIVE_PASS` (`1 << 26`, above the overlay, the HDR tier, `OIT_ENTITY` and `TRANSLUCENT_DRAW_FLIP`). That way every transform applies to them too.

After `entity_geometry`, the world frame calls `route_additive_pass`, which copies the tagged quads, untagged, into the additive stream. Each original stays in place as a zero-area quad, so the entity spans, motion marks and prepared-copy offsets that count vertices up to it stay correct. This follows the screen path, where `HudBatch::depth_glint_since` puts the eyes in an additive run after the body.

Cost when no mod draws a dragon: one thread-local `Cell<bool>` read per frame. The move itself is `#[cold]` and runs only on a frame where a draw began an additive pass. A block entity draw that drew one is not kept, because a kept copy would replay the tagged quads on frames when no draw sets the flag. Outside the world frame (a screen's scene, a first-person hand), the tagged quads draw in their own stream with the body's blending.

### Files

- `crates/sunrise-client-gameplay/src/game/mobs/dragon_client.rs`:
  - `DragonPreview` keeps `death_time` (from the dragon, or `DragonDeathTime` in saved data).
  - New `PosedDragon` and `posed_dragon_geometry`.
  - `dragon_geometry_as` takes `posed: Option<PosedDragon>`, which supplies the light and the death time, tags the eyes and adds the rays. The world dragon and the screen dragon pass `None`, so their output is unchanged.
- `crates/sunrise-client-gameplay/src/game/modding/native_block_entity_draw.rs`:
  - `ADDITIVE_PASS`, `route_additive_pass` (cold `move_additive_pass`) and `BlockEntityDraw::begin_additive_pass`.
  - An `additive` flag that `KeptGeometry::render` resets and checks before keeping.
- `crates/sunrise-client-gameplay/src/game/game_client.rs`: the route call after `entity_geometry`.
- `crates/sunrise-client-gameplay/src/game/interface/gui_entity.rs`: `draw_world_entity_with` handles the dragon by kind and by handle, and submits the body and then the tagged additive quads under the pose.
- `crates/sunrise-mod-vocab/src/host/draw.rs`: the `entity` rustdoc (the dragon is no longer refused).
- Change note `crates/sunrise-mod-vocab/changes/block-entity-draw-context-entity-dragon.toml`.
- Book: "Living entities in a block or a hand" in `docs/modding/src/how-to/client/model-drawing.md`.
- Daily row in `tools/ci/ignored-tests/daily-sunrise-client-gameplay-world-entity-draw.txt`.

### Tests

- `the_world_frame_moves_a_draws_additive_quads_to_the_additive_stream` (unit): checks that nothing moves without the flag, that tagged quads move untagged and leave zero-area quads behind, and that the flag is consumed once.
- `a_world_draw_draws_the_ender_dragon_with_its_eyes_added` (daily, prepared data): covers:
  - body at the draw's light, then the tagged eyes (full bright, `OIT_ENTITY`)
  - head to `-z` and tail to `+z`, swapped by a half turn
  - a moved pose moves body and eyes alike
  - no rays or dissolve while alive; dissolve and tagged rays with `DragonDeathTime`
  - an existing dragon drawn at the pose
  - `BadData`, and `NoEntity` for a part or a gone dragon
- The base PR's `a_world_draw_draws_mobs_through_their_renderers_under_the_pose` no longer expects the dragon to be refused.

## Kind

- [x] feature: something new for mods (Mod API)

## Layer

Mod API behaviour (`sunrise-mod-vocab` rustdoc only, no new item), implemented in `sunrise-client-gameplay`. No new host route, hook or dependency.

## Vanilla reference

- Minecraft 26.3 `EnderDragonRenderer.submit` / `extractRenderState` (`-yRot`, `deathTime = dragonDeathTime + partialTicks`, `RenderTypes.eyes`, `submitRays` with `RenderTypes.dragonRays`, `DYING_RENDER_TYPE` = `entityCutoutDissolve`).
- `SpawnerRenderer.submitEntityInSpawner`, `EnderDragon.readAdditionalSaveData` (`DragonPhase`, `DragonDeathTime`).
- Use case: Hostile Neural Networks' Data Center ghost for the ender dragon data model.

## Self-check

EVIDENCE_PLACEHOLDER
