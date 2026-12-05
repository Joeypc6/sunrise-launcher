> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: A monster spawner can't make the ender dragon

In vanilla 26.3 a monster spawner or spawner minecart whose `SpawnData` is `{id:"minecraft:ender_dragon"}` spawns the dragon. `BaseSpawner.serverTick` loads it with `EntityType.loadEntityRecursive`, and `EnderDragon` is a `Mob`, so it also takes `checkSpawnObstruction`, `finalizeSpawn`, the configured equipment and `spawnAnim`. The one-dragon handling of `/summon` and loading does not apply: vanilla allows a spawner dragon when another dragon is outside the nearby box.

In Sunrise (after #7246, which makes spawners create any other entity type) the dragon is refused as a null entity, and the spawner delays.

To do:
- Load the dragon from spawner data, with the attempt's yaw.
- Run its `Mob` steps: `mob_spawn_position_check`, `finalize_spawn` with `SpawnReason::Spawner` and `Mob.finalizeSpawn`'s draws (follow-range triangle, handedness), the configured `equipment`, and entity event 20.
- Decide how Sunrise's single `dragon` slot holds a second dragon, or keep the gap and say why.
- Add non-mob dragon cases to `tools/test_spawner_parity.py`.

Code: `load_spawner_entity_tree` in `crates/sunrise-gameplay/src/game/mobs/spawner.rs`.
