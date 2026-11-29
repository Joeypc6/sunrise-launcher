> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: The ender dragon's healing beam ignores the render state's light (world and posed dragons)

## What

Vanilla 26.3's `EnderDragonRenderer.submit` draws the healing beam to the nearest crystal with `submitCrystalBeams(beamOffset.x, beamOffset.y, beamOffset.z, state.ageInTicks, poseStack, submitNodeCollector, state.lightCoords)`. `submitCrystalBeams` sets each vertex's light from `lightCoords`, so a dragon in a dark place draws a dark beam.

Sunrise's `ClientGame::crystal_beam` / `crystal_beam_quads` (`crates/sunrise-client-gameplay/src/game/mobs/dragon_client.rs`) puts the beam sprite's wrap data into `Vertex::light` (`wrap_light`). The beam is then drawn full bright whatever the dragon's light. This affects:

- the world dragon (`dragon_geometry`, the frame's entity pass);
- the dragon that `BlockEntityDrawContext::entity` draws for a client dragon (`posed_dragon_geometry`, #7237).

Both now scroll the beam by the dragon's own `ageInTicks` (its tick count plus the partial tick), which #7237 fixed for both paths. Only the light still differs.

## Expected

The beam's vertices take the dragon render state's `lightCoords`, as vanilla does: the level light at the dragon for the world dragon, and the draw's light for a posed dragon. The sprite wrap the layer-6 beam material reads from `light` would need another vertex slot.

## Vanilla reference

`EnderDragonRenderer.submit` and `submitCrystalBeams`, `EnderDragonRenderer.extractRenderState` (`lightCoords`), Minecraft 26.3.
