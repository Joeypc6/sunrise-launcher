> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Fable 5.2), not by Joeypc6 personally.

Title: `perf(gameplay): read a ticking block entity once per visit in block_entities.tick`

## What and why

Fixes #7288, together with #7396. #7396 indexes the per-tick part tables by registry slot (which removes the SipHash of a mod's type id in `dispatch_block_entity_tick`) and reads client block entities once. This PR is the server side's `block_entities.tick` pass only. It reads each ticking block entity once per visit, names the sampler's label once per run of a kind, and re-checks a mod slot's entry with the same single read.

The issue measured about 0.78 µs per ticking mod block entity per tick, and that figure included the mod's own hook work. A later repro from another session, with an empty native ticker, measured about 0.2 µs per block per tick against about 0.03 µs for a furnace. This PR does not claim either number. No before/after timing was measured for this PR: the local bench never completed. The change is stated as lookups removed, counted by reading the code (below).

Vanilla's `Level.tickBlockEntities` checks `isRemoved()` and `shouldTickBlocksAt(pos)`. Then `LevelChunk.BoundTickingBlockEntity.tick` checks `blockEntity.isRemoved()` and `hasLevel()`, then `LevelChunk.isTicking(pos)` (world border, `BLOCK_TICKING`, `areEntitiesLoaded`), then `getType().isValid(getBlockState(pos))`. Only then does it call the ticker it bound once in `LevelChunk.createTicker`, and it resets `loggedInvalidBlockState = false` after a valid tick. Sunrise's pass read each block entity's slot and row in separate lookups, and read the row again only for the sampler's label.


### Cause (base 27ad877a778c2cbe08603451037260283529a8f6), per ticking mod block entity, game loop `()`, no mod disabled

The keyed lookups, in order:

| Where | Lookup |
|---|---|
| `crates/sunrise-gameplay/src/game/blocks/block_entity_ticks.rs:354` `is_live(ticker)` | `live` map, then `map.contains_key` |
| `:356` `is_asleep(&pos)` | the `asleep` set |
| `:369` `get(&pos)` | the map |
| `:404` `get(&pos).map_or("", ticker_name)`, only for the sampler's label | the map, plus `entity_id`'s name check |
| `crates/sunrise-gameplay/src/game/native_hooks/block_entity_tick_server.rs:359`, `tick_mod_block_entity_loaded` | `get(&pos)`, the map |
| `:365` | `generation(&pos)` |
| `:368` | `world.block`, the chunk map |
| `:375` | `mod_ticking(state, type)` |
| `:403` | `clear_ticker_warning`, the `live` map |

That is 10 keyed lookups, counting `is_asleep`. A vanilla block entity paid 5 in the pass: live, `contains_key`, asleep, `get`, and the sampler's `get`. A mod slot's re-check (`S::RECHECK`) paid 3: `is_live` (live, `contains_key`) and `get`.

### Fix (head cf785f17588a6059b227283eec7ec58e18770ac5)

- `crates/sunrise-level/src/block_entities.rs:1347` `BlockEntities::live_entity`: the live block entity and its generation for a slot from `tickers`, one read of each table. Its code and doc, and its test `live_entity_returns_entry_and_generation_only_for_live_slot` (`:1896`), are byte-identical to #7396's hunks in this file. Whichever of the two merges first, the other drops them on rebase.
- `block_entity_ticks.rs:374`: the pass reads the slot and the block entity once with `live_entity`, after the `is_asleep` check (`:356`) and the border test. A sleeping hopper still checks `is_live` for its cooldown, as before. The generation it returns is not used here. The mod path's generation is read inside the published `tick_mod_block_entity_loaded`, which keeps its body, so the generation saves no read in the pass.
- `block_entity_ticks.rs:404`: after a mod's slot (`S::RECHECK`), the re-check reads the same way, with `live_entity` instead of `is_live` + `get`.
- `block_entity_ticks.rs:341`: the sampler's entity id is computed once per run of a kind, not by a map read and a name check per entity. `ticker_name` depends only on the variant, and `TickedKind` maps variants one to one. `set_chunk` and `set_entity` (`:414-415`) still run per entity, because a tick can `clear_work`.

After the fix (game loop `()`, counting `is_asleep`):

| Block entity | Base | Head | Head lookups |
|---|---|---|---|
| Mod | 10 | 9 | asleep; `live_entity` (live, map, generations); then in `tick_mod_block_entity_loaded`, as on the base, `get`, generation, chunk, `mod_ticking`, `clear_ticker_warning` |
| Vanilla | 5 | 4 | asleep; `live_entity` (live, map, generations) |

On both, the sampler's name check runs once per kind run instead of once per entity. A mod slot's re-check stays at 3 lookups: `live_entity` reads live, map and generations where `is_live` + `get` read live, `contains_key` and the map.

Unchanged, on purpose:
- `tick_mod_block_entity`, `tick_mod_block_entity_loaded` and the rest of `crates/sunrise-gameplay/src/game/native_hooks/` have no diff. Every mod block entity tick of the pass enters both, exactly as on the base, with the same bodies and bindings.
- Of the published fn-replace targets (`docs/modding/migration/gameplay-crates-targets.tsv`), only the pass loop `tick_block_entities_with` has a changed body. Its signature is unchanged. `tick_block_entities`, `tick_mod_block_entity` and `tick_mod_block_entity_loaded` are byte-identical to the base. The client's ticker pass and its `[[inject]]` point `tick_client_block_entities` are not touched.
- Order, removal, `isRemoved`, the chunk test, the owner check before the slots, the state check on every visit and the warning are all as on the base. Only `is_live` moved: it now comes after `is_asleep` and the border test. All three are pure reads.

### The issue's candidates, one by one

- Position lookups in the pass: 10 → 9 per mod block entity and 5 → 4 per vanilla one, counting `is_asleep`. The sampler's map read is gone, and `is_live` + `get` became one read of each table. The re-read in `tick_mod_block_entity_loaded` stays, because it is a published target and keeps its body.
- `block_entity_owner_disabled(m.id())`: unchanged. It returns after one atomic load (`any_mod_disabled`) when no mod is off.
- `work::set_entity(entity_id(ticker_name(..)))`: fixed. The map read and the per-entity name check are gone. Covered by the Linux-only daily `each_mod_tick_runs_under_the_mod_block_entity_label`.
- `self.level(dim)`, `block_entity_ref`, `ResidentBlockEntityAccess::new`, `BlockEntityScope::new`: not changed. They are inside the published `tick_mod_block_entity_loaded`, and they are field reads, one short `&str` compare and struct literals, with no allocation and no lookup. Their cost is not measured.
- `slot.before` / `slot.after`: no work for the game's own loop. `()` has `#[inline(always)]` empty bodies and `RECHECK = false`.
- The crossing (`dispatch_block_entity_tick`): its part lookup is #7396's (part tables indexed by registry slot). The rest of the dispatch is generated code shared by every keyed hook.
- With the profiler on, which the issue's captures had, each mod call also runs the profiler's enter/leave timing guard. Vanilla furnaces don't.

### Not done

- The part tables and the client pass: #7396 (Closes #7315).
- Binding a mod ticker once and handing it to `tick_mod_block_entity_loaded`, which would drop its re-read and the warning-clear lookup. Doing that without changing what a mixin on that published target sees needs its own design.
- Batching several tickers of a mod into one host entry: #1051 (related, not overlapping).
- A poisoned mod's later block entities still get their after-slot: #7314, fixed by the open #7357. The panic test here pins only the entries up to the panic, so it holds with or without #7357.

Files:
- `crates/sunrise-level/src/block_entities.rs` (identical to #7396's hunks);
- `crates/sunrise-gameplay/src/game/blocks/block_entity_ticks.rs`.

Tests:
- `crates/sunrise-client/src/cut_layout/game/native_hooks/block_entity_tick/bound_tests.rs`: new, mounted in `block_entity_tick_server.rs`.
- `block_entity_tick/tests.rs`: `with_mods_game`, shared with `with_ticker_mods`.
- `tools/ci/ignored-tests/daily-sunrise-client-bound-block-entity-ticks.txt` and `tools/test_areas.toml`.

No new per-tick work: each change only removes or merges lookups.

Overlapping PRs:
- Merged with main 826b327b6cf29781b66f99fa4a4218e8047731aa (one conflict in `sunrise-level/src/block_entities.rs`, both sides kept: `live_entity` and the capability listener from #7355). Main includes #7207 (its test sits next to `with_ticker_mods`, which now calls `with_mods_game`) and #7126.
- #7396 overlaps on `live_entity` only, with identical code. It covers the part tables and the client pass, which this PR no longer touches.
- #7357 touches the after-slot behaviour the panic test leaves open.
- #7101 (sculk tracking) also edits `sunrise-level/src/block_entities.rs`, in another part of the file.
- #1051 is related.

## Kind

- [x] perf: same behaviour, less work

## Layer

Server gameplay (`sunrise-gameplay`): the block entity pass loop only. Level storage (`sunrise-level`): the ticker list read, shared with #7396.

No Mod API change, no new hook or host route, no dependency. Published targets: of the tsv's targets, only `tick_block_entities_with`'s body changed.

## Vanilla reference

- Minecraft 26.3 `Level.tickBlockEntities`: the ticker list in order, `TickingBlockEntity.isRemoved`, `shouldTickBlocksAt`.
- `LevelChunk.BoundTickingBlockEntity.tick` (read with `tools/rea_vanilla.py`): `isRemoved()`, `hasLevel()`, `isTicking(pos)`, `getType().isValid(getBlockState(pos))`, `ticker.tick`, then `loggedInvalidBlockState = false`. An invalid state warns once while the flag is clear. The ticker is bound once in `LevelChunk.createTicker`.
- `LevelChunk.RebindableTickingBlockEntityWrapper.rebind`: a replaced block entity keeps its slot.
- No differential harness for the mod path: mod block entities have no vanilla counterpart. The vanilla entries of the server pass now read `live_entity` and the cached sampler id. Their harnesses, on the base and on the head:
  - `block_entity_tickers`: not run locally; relying on CI
  - `furnace`: not run locally; relying on CI
  - `furnace_loaded_total`: not run locally; relying on CI
  - `pot_hopper`: not run locally; relying on CI
  - `spawner`: not run locally; relying on CI
  - `trial_spawner`: not run locally; relying on CI
  - `vault`: not run locally; relying on CI
  - `crafter`: not run locally; relying on CI
  - The rest of `python tools/parity.py --changed origin/main --list`'s selection: left to CI.

## Self-check

Not run locally at head `cf785f17588a6059b227283eec7ec58e18770ac5`: tests, clippy, `pr_ready`, the parity harnesses and the bench. Relying on CI. An earlier local build of this branch stopped on a compile error in the new test (its part lacked a `BlockPart` impl); the last two commits fix that and have not been compiled.

- Ran here (no build), on the earlier head 976102e2c203bc0e06c728a4f4547c74f64bd4e2 (since then: the merge of main and the test fix):
  - `rustfmt --edition 2024` on the changed files.
  - `PYTHONUTF8=1 python -m unittest tests.test_mod_api_boundary tests.test_recursive_wire tests.test_mod_api_struct_kinds tests.test_test_areas`: 55 tests OK.
  - `tools/hotspots/check_lists.py` and `check_stand_ins.py`: clean.
  - `tools/ci/check_ignored_test_rows.py`: 0 problems.
- Left to CI:
  - The fn-replace check: CI's `fn-replace-check` job (Linux, signed SDK).
  - The hot paths: CI's `hot-paths` job (Callgrind needs Linux). `server.tick.hoppers_*` runs vanilla block entities through this pass.
  - The internals surface: CI's `surface-report` job.
- New tests:
  - `sunrise-level` `block_entities::tests::live_entity_returns_entry_and_generation_only_for_live_slot`: #7396's test, verbatim.
  - `sunrise-client` `cut_layout::game::server_side::native_hooks_server::block_entity_tick::bound_tests`, daily, each in its own child process, with a real mod ticker and the type's owner published:
    - `mod_block_entities_tick_in_ticker_order_only_in_block_ticking_chunks`: ticker list order over two passes. One in a loaded chunk outside simulation distance never ticks.
    - `a_removed_or_replaced_mod_block_entity_ticks_no_more_as_the_old_one`: removed by a slot mid-pass (the pass's `live_entity` read), removed between passes, and replaced in place by a new instance, both between passes and by the visiting slot (the re-check's `live_entity` read).
    - `a_bound_ticker_checks_its_block_state_on_every_visit`: glass under the ticker stops it, a valid lit state ticks, glass again stops it, and the default state ticks.
    - `a_disabled_mods_ticker_stops_until_the_mod_is_on_again`: the pass's owner check. No tick and no after-slot while the mod is off.
    - `a_mod_disabled_by_the_visiting_slot_does_not_tick_that_entry`: a slot turns the mod off after the pass's check. `tick_mod_block_entity`'s owner check keeps the entry from its tick and its after-slot.
    - `each_mod_tick_runs_under_the_mod_block_entity_label` (Linux only; a Windows run cannot show it): a furnace, A, a daylight detector, then B. Both mod ticks run under `mod_block_entity`. The test fails if the per-kind sampler id is not renamed when the kind changes.
    - `a_panicking_ticker_is_isolated_and_the_pass_goes_on`: the pass returns `Ok`, and the mod's ticker stays off from the panic on. After-slots are pinned only up to the panicking entry (#7314, #7357).
- Regression, reached indirectly (server only):
  - `block_entity_tick::tick_tests`, including `invalid_resident_ticker_warns_once_until_a_valid_tick` and #7207's `a_client_loaded_pack_ticks_native_block_entities_on_the_integrated_server`.
  - `block_entity_tick::tests` and `block_entity_ticks::*` (slot mutation, slot guard, jukebox, furnace).
  - `block_entity_part_state_tests`, `block_entity_on_load_tests` and `block_entity_on_load_routes_tests`.
  - `native_live_holder_tests`, `spill::tests` and `native_hooks::tests`.


Tried in game: no: perf only, nothing visible changes; covered by the daily fixtures (not run locally at this head).
