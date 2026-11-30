Title: Mod API: `pre_remove_side_effects` has no dimension (`LevelHost` has no dimension id)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** GT5u's `onBlockDestroyed` runs per world: a removed machine notifies its multiblock and network in that dimension.

**Today:** `pre_remove_side_effects` gets a `LevelHost` with no dimension, so a mod can't tell which level the block was removed from.

**Workaround:** the port does its removal work in `BlockPart::affect_neighbors_after_removal`, which has the level.

**Ask:** the dimension (or a level handle) in `pre_remove_side_effects`, matching vanilla's `BlockBehaviour.affectNeighborsAfterRemoval(state, level, pos, ...)`.

**Found by:** our GregTech 5 Unofficial (GTNH) port. Confirmed on our local base of main `8207f6d6aa` (not re-checked on the newest main). The port has a workaround, so this is not urgent; we are not claiming it.
