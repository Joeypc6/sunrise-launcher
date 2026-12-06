> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Behaviour change:** yes. A lit crop and a lit lower pitcher crop can now ask a soil Part a second time from their inherited vegetation rule. For a crop this happens only when its first answer was `None`; a lit lower pitcher crop always asks twice and ignores the first answer. The second answer decides, as in NeoForge. Before this fix, the second call was dropped when the read came through `Level::can_survive`. Unmodded results do not change.

**Head:** 6e595074e1982cd36fea9371455e354fec0dd07e. The runs below are at 34a255cdf4ed157c8042ff85460d81d233d84915. The last commit, 6e595074e1, changes wording only: "lit pitcher crop" becomes "lit lower pitcher crop" in the hook rustdoc, `placing-a-block.md` and the change note. No code changes. This merges main at 5fe86142c49e6a6b57cc83960dbc6640ba3db46e. The `tools/test_areas.toml` conflict keeps main's line and re-adds `soil_query_guard_tests.rs`. Main has moved since; the newer main still merges cleanly, though it changed `tools/test_areas.toml` again.

**Prior blockers**

1. Sequential survival calls.
   - The fix: the guard no longer allows each hook only once per query (`crates/sunrise-gameplay-common/src/game/native_hooks/survival_query_guard.rs:88`).
     - Sequential callbacks run.
     - A nested callback for the same candidate is still refused, and so is a query for it.
     - Re-entry through other positions is still bounded by the 16-frame depth limit (`survival_query_guard.rs:7`). That limit counts every query and callback frame, as on main.
     - The `PartHook` bits and their callers are removed.
   - Client daily `cut_layout::game::soil_query_guard_tests::a_lit_crop_asks_its_soil_again_from_its_vegetation_rule_through_the_level_handle` goes through the live `Level::can_survive`:
     - A lit lower pitcher crop on farmland with a soil veto gives `Ok(false)`, with 2 soil calls.
     - Lit wheat with no answer gives `Ok(true)`, with 2 calls.
   - Unit test: `nested_queries_callbacks_and_excessive_nesting_are_refused_but_sequential_callbacks_run`.
2. Guard position.
   - `SoilQuery` carries `plant_pos` (`crates/sunrise-world/src/level/mod.rs:489`). Every call site passes the plant's own position, and the guard keys on it (`crates/sunrise-gameplay-common/src/game/native_hooks/can_sustain_plant.rs:30`).
   - Parts are not given `plant_pos`, and the hook arguments are unchanged.
   - Client daily `cut_layout::game::soil_query_guard_tests::a_chorus_shape_update_guards_the_plant_not_the_block_above_its_soil_position` probes the guard inside the soil callback of a chorus shape update, where the ground is two blocks below the plant. A query for the plant is refused; a query for the block under it is allowed.
3. Unused-hook reads and cost.
   - Presence is read once per block operation. `Sim` asks `asks_can_sustain_plant` on its first soil question, caches the answer, and reuses it for later questions and for growth speed (`crates/sunrise-world/src/level/survive.rs:463`, `crates/sunrise-world/src/level/tick.rs:871`).
   - With no soil Part, `before_can_sustain_plant` is not called at all in release builds; a debug build runs it once from the `debug_assert!` at `survive.rs:532`, which checks that a level answering it also reports a listener.
   - Crop and pitcher crop survival read the ground for the soil only when a Part listens (`survive.rs:479`, used at `:206` and `:251`). The first presence read and the soil ask are out of line (presence read at `survive.rs:471`, soil ask at `:488`), so the unmodded survival match keeps its size.
   - On the game levels the presence check is `has_part_hook`: one `OnceLock` read and a table index. `SurvivalReadLevel` and `DryLevel` now implement it too.
   - A `debug_assert!` in `ask_soil` (`survive.rs:532`) checks the trait rule: a level that answers `before_can_sustain_plant` must say so in `asks_can_sustain_plant`.
   - World daily `level::survive_tests::a_crop_reads_its_ground_for_the_soil_only_when_a_soil_part_listens` counts block reads: 0 in the dark and 1 in light with no subscriber, then 2 soil calls with one.
4. Dailies. All rows pass at the head above (see below).
   - The two client rows are tagged `child-process` in the new file `daily-sunrise-client-soil-query-guard.txt`.
   - The old-guard check:
     - Old-guard setup: I restored `base.rs`, `can_sustain_plant.rs` and `survival_query_guard.rs` from 219085f6c5095e80234b3be3c06a72dd70c5baa7, with only a `..` added to the `SoilQuery` pattern so it compiles.
     - With that, both client tests fail. The pitcher case gives `Ok(true)` instead of `Ok(false)`. The chorus probe gives `(true, false)` instead of `(false, true)`.
     - That check ran on the earlier head b62facd2932d2a692bf0643506b5287f3a666ac7. Those three files have not changed since.

**Cost on the unmodded path**

- No world reads are added, and no allocation.
- Each block operation that asks a soil question pays one presence check (a `OnceLock` read and a table index) instead of the dispatch's own check.
- Workload and harness:
  - Workload: `Behaviours::can_survive`, repeated with no soil Part installed.
  - Level: a test level whose `asks_can_sustain_plant` and `before_can_sustain_plant` call the real `mod_api::__private::has_part_hook`.
  - The harness is committed as a daily test that also checks the vanilla answers: `level::soil_survival_bench::crops_without_a_soil_part_keep_vanilla_survival_and_report_their_time`.
- Measurement setup:
  - Build: `cargo test --release`.
  - Machine: one Linux x86_64 machine, with a load average of 1.0 to 2.7 during the runs.
  - Runs: 2,000,000 calls per case, 5 runs per process. That gives 4 processes per side, with base and head interleaved.
  - Metric: the median of the per-process medians, in ns per call.
  - Base: main 5fe86142c4, with the same harness adapted to main's trait.
    - The adaptation: main's level does one `has_part_hook` in `before_can_sustain_plant`.
    - It leaves out main's guard borrow, so the comparison favours base.

| Case | Base | Head |
| --- | --- | --- |
| Lit wheat | 67.2 | 70.2 |
| Dark wheat | 16.4 | 16.6 |
| Lit lower pitcher crop | 88.0 | 91.9 |
| Dark lower pitcher crop | 22.2 | 21.6 |
| Dandelion on grass | 68.7 | 70.2 |

- The extra cost is 3 to 4 ns on a lit crop survival check and about 1.5 ns on vegetation. Dark crops are unchanged.
- Before the out-of-line split, the same harness measured +6 ns on dark wheat and +10 to 18 ns on pitcher crops. That came from code size in the survival match.
- Survival runs on neighbour shape updates; growth speed runs on random ticks.

<details><summary>Base harness change (not committed)</summary>

```diff
@@ -33,16 +33,15 @@
         &self,
         _: &Ticks,
         _: Option<&PreviewBlocks>,
-        _: SoilQuery,
+        _: BlockStateId,
+        _: BlockStateId,
+        _: BlockPos,
         _: &mut Option<bool>,
     ) -> bool {
-        // The game's dispatch returns here when no soil Part listens.
+        // Base: the game dispatch returns here when no soil Part listens (its guard borrow is left out).
         let _ = mod_api::__private::has_part_hook(mod_api::HookId::CanSustainPlant);
         false
     }
-    fn asks_can_sustain_plant(&self) -> bool {
-        mod_api::__private::has_part_hook(mod_api::HookId::CanSustainPlant)
-    }
 }
```

The command, in each worktree: `SOIL_BENCH_CALLS=2000000 cargo test --locked --release -p sunrise-world --lib -- --ignored --exact --nocapture level::soil_survival_bench::crops_without_a_soil_part_keep_vanilla_survival_and_report_their_time`

</details>

**Rollup fixes, all done**
- Hook rustdoc (`crates/sunrise-mod-vocab/src/hooks/can_sustain_plant.rs`) and the change note now cover:
  - Mushroom: the soil is asked before the light override tag, and the tag wins.
  - `ground_pos + facing` holds only in survival. It does not hold for chorus shape updates, off-centre growth probes or the block under a chorus stalk.
  - Stems still ask through vegetation survival and the shared growth speed. The stem's fruit-support read does not ask.
  - Only a lit crop whose soil answered `None`, and any lit lower pitcher crop, ask a second time.
  - The tri-state order at each call site.
- Docs:
  - `content-mods.md` now describes client prediction on both sides.
  - `placing-a-block.md` and `level_blocks.rs` describe the tri-state order at each call site and client Parts.
  - `is_fertile.rs` says that a soil's yes admits an untagged block.
- New implementation comments are one line or removed: `survive.rs`, `place.rs` (chorus connections, with no order claim), `shapes.rs` and `can_sustain_plant.rs`.

**Verification and gaps**

All results below are at 34a255cdf4ed157c8042ff85460d81d233d84915, on a Linux x86_64 machine.

| Command | Result |
| --- | --- |
| `cargo test --locked -p sunrise-gameplay-common --lib native_hooks::survival_query_guard` | 1 passed |
| `cargo test --locked -p sunrise-world --lib -- --include-ignored level::soil_survival_bench level::survive_tests level::fertile_tests` | 18 passed |
| `cargo test --locked -p sunrise-client --lib -- --include-ignored cut_layout::game::soil_query_guard_tests cut_layout::game::declared_vegetation_tests cut_layout::game::server_side::native_placement_state_tests` | 13 passed |
| `cargo +1.99.1 clippy --locked -p sunrise-world -p sunrise-gameplay-common -p sunrise-mod-vocab --all-targets -- -D warnings` | clean |
| `cargo +1.99.1 clippy --locked -p sunrise-client --lib --tests -- -D warnings` | clean |
| `python3 tools/ci/check_ignored_test_rows.py` | 0 problems (7750 daily rows) |
| `python3 -m unittest tests.test_test_areas` | 23 tests OK |
| `python3 tools/test_areas.py coverage --files` | the new files are claimed; `native_survive.rs` is unclaimed, as on main (this PR only edits it) |

- The world run covers:
  - all 14 rows in `daily-sunrise-world-can-sustain-plant.txt`: the 12 earlier rows, the new read-count row and the timing row
  - `a_soils_answer_comes_before_the_plants_may_place_on`, the soil daily already on main
  - the piston test
  - 2 fertility tests
- The client run covers:
  - the 2 soil-guard rows
  - declared vegetation
  - all 10 placement-state tests, including both rows of `daily-placement-state-read.txt`

Not run: the full daily matrix, the parity harnesses, and Windows/macOS.
