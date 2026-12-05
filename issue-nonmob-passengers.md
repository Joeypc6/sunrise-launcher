> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: The entity loader drops passengers that are not mobs, general types or bolts

In vanilla 26.3 `EntityType.loadEntityRecursive` loads every entity under `Passengers`, whatever its type, and forces it onto its vehicle: an armor stand on an armor stand, a boat on a minecart, a minecart on a boat.

Sunrise's shared loader (`/summon`, spawners, structure placement, chunk loads; `load_passengers` in `crates/sunrise-gameplay/src/game/world/persist.rs`) keeps a passenger only when it is a mob, a general entity type or a lightning bolt. Any other passenger stays as raw data on its vehicle and is not an entity in the level.

Repro: `/summon minecraft:armor_stand ~ ~ ~ {Passengers:[{id:"minecraft:armor_stand"}]}` makes one stand in Sunrise and two in vanilla. A monster spawner with that data does the same (found while testing #7246).

To do: load and mount every passenger kind the root loaders know, and extend `summon_tree_uuids` to match.
