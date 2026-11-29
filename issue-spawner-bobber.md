> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: A spawner of fishing bobbers keeps no hook, so later attempts in the tick don't count it

## What

Vanilla 26.3 builds `FISHING_BOBBER` from `FishingHook::new`, so a spawner that names `minecraft:fishing_bobber` adds an ownerless hook to the level. The hook discards itself on its first tick (`FishingHook.tick`: `shouldStopFishing` with no owner). Until then it is in the level, and the spawner's later attempts in the same tick count it against `MaxNearbyEntities` (`BaseSpawner.serverTick` → `getEntities(...).size()`).

Sunrise's spawner loader (`load_spawner_entity_tree`, from #7246) keeps no hook without a caster. The attempt counts, with its level event and `entity_place`, but nothing stays resident. So a later attempt in the same tick doesn't see the hook, and a spawner with `SpawnCount` above 1 can make up to `SpawnCount` hooks where vanilla makes one per tick once the cap is reached.

## Expected

An ownerless hook stays in the level until its first tick and is counted by the spawner's nearby check, as vanilla does. Then it discards itself.

## Vanilla reference

`EntityTypes.FISHING_BOBBER`, `FishingHook.tick` / `shouldStopFishing`, `BaseSpawner.serverTick`, Minecraft 26.3.
