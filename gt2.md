Title: Mod API: a scheduled `tick_block` can't read its block entity (data, slots, capabilities) or the game time
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** a machine that schedules its next step with a block tick wants to advance its own progress in that tick.

**Today:** `tick_block` gets `&mut dyn LevelWriteHost`: no block entity data, no slots, no capabilities and no game time. `block_entity_save_additional`'s `LevelHost` has no game time either.

**Workaround:** the scheduled tick only wakes the block entity's ticker, and the save hook reads a game time stored from a `level_tick_pre` hook.

**Ask:** block-entity access and the level's game time from a scheduled block tick, and the game time in the save hook, as vanilla's `ServerLevel` gives `tick` and `saveAdditional` callers.

**Found by:** our GregTech 5 Unofficial (GTNH) port. Confirmed on our local base of main `8207f6d6aa` (not re-checked on the newest main). The port has a workaround, so this is not urgent; we are not claiming it.
