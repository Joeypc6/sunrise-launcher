> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

## What and why

Fixes #6599. A monster spawner or spawner minecart never spawned a type that is not in the mob table: the ender dragon, an armor stand, a boat, a minecart, primed TNT. `SpawnerTypeFacts` has a row for every registered type, so these got past `EntityType.by`, `noCollision` and the spawn rules. Then `server_tick` asked `l.mob_type(&id)`, which has none of them, and delayed on every attempt. Vanilla's `BaseSpawner.serverTick` creates the entity with `EntityType.loadEntityRecursive`, which takes any entity type. It skips only the `Mob` steps for a non-mob. Apothic Spawners lets players set a spawner to any type, so on Sunrise those spawners sat idle.

Now a type outside the mob table goes on through vanilla's steps:

- `crates/sunrise-sim/src/mobs/spawner.rs`: the `server_tick` attempt continues in `spawn_entity` and does the following:
  - Asks the level whether it creates the type (`SpawnerLevel::spawner_entity`, new). A null entity delays.
  - Counts nearby entities by exact class (`count_spawner_entities`, new). The limit delays.
  - Draws the yaw (`snapTo(.., random.nextFloat() * 360, 0)`).
  - Runs the `Mob` steps only for `SpawnerEntity::Mob`, the dragon: `isUnobstructed`, `finalizeSpawn` when unconfigured, its equipment, `spawnAnim`.
  - Hands the entity to the level's spawn callback (`tryAddFreshEntityWithPassengers`), then pushes the level event and `ENTITY_PLACE`.

  Both new trait methods default to "cannot create" and 0, so other `SpawnerLevel`s are unchanged. The nearby-count box is now one helper, `spawn_area`, shared with the mob path.
- `crates/sunrise-gameplay/src/game/mobs/natural_spawning.rs` (`GameLevel`):
  - `spawner_entity`: every type but `player` and `fishing_bobber` is created. The dragon is the one `Mob`.
  - `count_spawner_entities`: walks the level's entity lists, the dragon and the End crystals by `EntityTypeTest.forExactClass`. All wooden boats are one `Boat` class and the chest boats one `ChestBoat`.
  - `admit_pending_entity` records an accepted entity's UUIDs, box and collision before the next attempt, as vanilla has already added it. So the later attempts' nearby count and `noCollision` see it (a boat is `canBeCollidedWith`).
- `crates/sunrise-gameplay/src/game/mobs/spawner.rs`:
  - `plan_spawner_mob` hands a type outside the mob table to `plan_spawner_entity`. That builds the tag as `load_configured_entity` does: the root at the attempt's yaw with pitch 0, every member at the position, and Peaceful passengers pruned. Then it stages the tree (`stage_entity_tree`) and returns `Planned::Entity`.
  - `add_planned_with_entities` adds each staged tree after the tick through `spawn_staged_entity_from_nbt`, the `/summon` loader, so every loadable kind works. A mod's join cancel keeps the entity out.
  - `ENTITY_PLACE` is posted with the entity's own context (`entity_event_by`). The dragon's `spawnAnim` is entity event 20 on it.
  - For the dragon, `finalize_spawn_at(.., SpawnReason::Spawner, spawner)` is told, as `/summon` tells it. Unconfigured data takes `Mob.finalizeSpawn`'s two draws from the lent level random (`finalize_spawn_left_handed`) and keeps `LeftHanded`.
  - Sunrise keeps one dragon a level, as `/summon` and loading do. With one present or accepted this tick, the attempt fails and the spawner delays.
- `docs/modding/src/how-to/world/spawning.md`: a paragraph on which hooks fire for these spawns.
- Daily row file `tools/ci/ignored-tests/daily-sunrise-client-spawner-any-entity.txt`.

Mob spawners do exactly what they did before: the mob-table path is unchanged, and the new methods run only for a type outside it. No per-tick work is added. The one shared cost is one extra empty `RefCell` borrow in `GameLevel::no_collision`.

Not in this PR:
- Trial spawners. Vanilla's `TrialSpawner.spawnMob` also creates non-mobs, but Sunrise tracks a trial spawner's spawns by mob UUID (`entity_block` / `entity_box` read only mobs). Out of scope here; tracked in #7135.
- The dragon's `mob_spawn_position_check` does not fire, because the hook lends an unspawned `Mob` and the dragon is not one in Sunrise.
- A spawner dragon's configured `equipment` table is not rolled.
- A load failure that only the loader finds (malformed data for a known kind) delays after the yaw draw, not before it as vanilla's null check does.

## Kind

- [x] fix: Sunrise differs from vanilla 26.3

## Layer

Server simulation (`sunrise-sim` spawner tick) and server gameplay (`sunrise-gameplay` spawner level and admission). No Mod API change, no new hook or host route, no dependency.

## Vanilla reference

- Minecraft 26.3 `BaseSpawner.serverTick`: `EntityType.by`, `noCollision(getSpawnAABB)`, custom rules or `SpawnPlacements.checkSpawnRules`, `EntityType.loadEntityRecursive(.., EntitySpawnReason.SPAWNER, e -> e.snapTo(pos))`, the `forExactClass` nearby count against `maxNearbyEntities`, `snapTo(.., random.nextFloat() * 360, 0)`, then `if (entity instanceof Mob mob)` for `checkSpawnRules` / `checkSpawnObstruction` / `finalizeSpawn` / `equip`, `tryAddFreshEntityWithPassengers`, `levelEvent(2004)`, `gameEvent(ENTITY_PLACE)` and `mob.spawnAnim()`.
- `Mob.finalizeSpawn` (`FOLLOW_RANGE` triangle, `setLeftHanded`), `EnderDragon extends Mob`. In 26.3 the wooden boats are all `Boat` and the chest boats `ChestBoat` (`EntityType.boatFactory` / `chestBoatFactory`).
- NeoForge: Apothic Spawners sets spawners to any entity type.

## Self-check

Short check as accepted by the reviewers: changed tests + clippy on the touched crates; the full `pr_ready --quick` block follows as a comment.

In step 2, `the_test_process_does_not_run_in_the_crates_folder` is a known Windows-only failure in unchanged code.

Head `5c435d51f78d9db1f5f4b7edbcb62521cc3ea39e`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d).

1. New and changed tests: `cargo test --locked --no-fail-fast -p sunrise-sim -p sunrise-client --lib -- --include-ignored mobs::spawner::tests cut_layout::game::server_side::spawner::tests::a_spawner_adds_armor_stands_up_to_its_nearby_limit cut_layout::game::server_side::spawner::tests::a_spawner_adds_boats_and_minecarts_and_counts_wooden_boats_as_one_class cut_layout::game::server_side::spawner::tests::a_spawner_adds_primed_tnt cut_layout::game::server_side::spawner::tests::a_spawner_adds_the_ender_dragon cut_layout::game::server_side::spawner::tests::a_mod_decides_whether_a_spawner_is_active cut_layout::game::server_side::spawner::tests::a_running_delay_counts_down_without_drawing cut_layout::game::server_side::natural_spawning::spawn_obstruction_fixture::spawn_entity_obstruction` (exit 0):

```
running 7 tests
test cut_layout::game::server_side::natural_spawning::spawn_obstruction_fixture::spawn_entity_obstruction ... ok
test cut_layout::game::server_side::spawner::tests::a_spawner_adds_boats_and_minecarts_and_counts_wooden_boats_as_one_class ... ok
test cut_layout::game::server_side::spawner::tests::a_running_delay_counts_down_without_drawing ... ok
test cut_layout::game::server_side::spawner::tests::a_spawner_adds_the_ender_dragon ... ok
test cut_layout::game::server_side::spawner::tests::a_spawner_adds_primed_tnt ... ok
test cut_layout::game::server_side::spawner::tests::a_spawner_adds_armor_stands_up_to_its_nearby_limit ... ok
test cut_layout::game::server_side::spawner::tests::a_mod_decides_whether_a_spawner_is_active ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 4844 filtered out; finished in 17.78s
running 8 tests
test mobs::spawner::tests::spawner_defaults_empty ... ok
test mobs::spawner::tests::read_pos_accepts_integer_numeric_tags ... ok
test mobs::spawner::tests::light_limits_decode_and_encode ... ok
test mobs::spawner::tests::invalid_ids_are_removed ... ok
test mobs::spawner::tests::load_without_potentials_shares_the_next_data ... ok
test mobs::spawner::tests::entity_data_sets_the_id_and_merges_into_the_next_entity ... ok
test mobs::spawner::tests::generated_spawner_keeps_no_potentials ... ok
test mobs::spawner::tests::incomplete_spawner_facts_for_a_registered_non_mob_refuse_at_load ... ok
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 3714 filtered out; finished in 0.00s
```

2. Touched crates' tests: `cargo test --locked --no-fail-fast  -p sunrise-sim -p sunrise-gameplay -p sunrise-client  --lib` (exit 101):

```
test result: ok. 338 passed; 0 failed; 4513 ignored; 0 measured; 0 filtered out; finished in 23.48s
test game::mods::tests::the_test_process_does_not_run_in_the_crates_folder ... FAILED
thread 'game::mods::tests::the_test_process_does_not_run_in_the_crates_folder' (38856) panicked at crates\sunrise-gameplay\src\game\modding\mods\mod.rs:1988:9:
test result: FAILED. 610 passed; 1 failed; 450 ignored; 0 measured; 0 filtered out; finished in 3.16s
test result: ok. 2952 passed; 0 failed; 770 ignored; 0 measured; 0 filtered out; finished in 134.46s
```

3. `cargo clippy --locked -p sunrise-sim -p sunrise-gameplay -p sunrise-client --all-targets -- -D warnings` with Rust 1.99.1, the CI toolchain (exit 0): clean.

- New daily tests in `sunrise-client`, module `cut_layout::game::server_side::spawner::tests`. They use prepared data through `crate::prepared_test_root::prepared_root(&[])`, with rows added:
  - `a_spawner_adds_armor_stands_up_to_its_nearby_limit`: with `SpawnCount` 4 and `MaxNearbyEntities` 2, two stands are added, because each attempt counts the earlier ones. No mob is added, and the delay is redrawn.
  - `a_spawner_adds_boats_and_minecarts_and_counts_wooden_boats_as_one_class`: an oak boat spawns. A birch-boat spawner with limit 1 beside it adds none (same class). A minecart spawns.
  - `a_spawner_adds_primed_tnt`: one primed TNT, and the delay is redrawn.
  - `a_spawner_adds_the_ender_dragon`: the dragon spawns within the spawn range. A second spawn tick keeps the one dragon.
- Regression: the existing spawner tests (`cut_layout::game::server_side::spawner::tests::a_mod_decides_whether_a_spawner_is_active`, `a_running_delay_counts_down_without_drawing`), the spawner batch and admission cases in `cut_layout::game::server_side::natural_spawning::spawn_obstruction_fixture::spawn_entity_obstruction`, and `sunrise-sim` `mobs::spawner::tests`.
- Python checks run here without a build: `tests.test_mod_api_boundary`, `tests.test_recursive_wire`, `tests.test_mod_api_struct_kinds` (35 tests, OK), `tools/hotspots/check_lists.py`, `tools/hotspots/check_stand_ins.py`, `tools/ci/check_ignored_test_rows.py` (0 problems). `rustfmt --edition 2024` ran on every changed .rs file.

Tried in game: no.
