> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Behaviour change:** yes. Mods can draw living entities in block, entity and hand draws (`BlockEntityDrawContext::entity`). This round bounds a posed dragon's work. It also makes a nested dragon's reservation visible to later callbacks, draws a posed player's items once by the draw's light, and takes the posed-draw tracking off the stock entity path.

**Head:** `384ec93ff4eb5edb38c42bd43e0d305a2157ef4f`. It is three commits on `7f8af2d0636a21f143ccfe57648b7f8ddc2026d0`: `12995010fbd8d56ebd4606ff074c7e7a8248f137`, `6b23ebf6df6faf52ed8018ffa8cccdb2d4c96df8`, then `384ec93ff4`. The base is still `327dedb1bea23ec709c3878e675960a99b4d71bc`. `git merge-tree --write-tree` against current main `3a661fd9ccd103799318ed43dbaaccd02f0fc228` is clean, with no conflicts.

## Prior blockers

1. **Dragon work bounded before geometry.**
   - Only a dragon made from data has its `DragonDeathTime` capped. The cap is 200, the tick at which the server's `EnderDragon.tickDeath` removes the dragon (`crates/sunrise-client-gameplay/src/game/mobs/dragon_client.rs:96`; `posed_death` at `:103`).
   - An existing client dragon keeps counting past 200 while it waits for the remove packet, as vanilla does. It draws at its real death time.
   - In both cases `posed_dragon_quads` (`dragon_client.rs:290`) counts the body, the emissive copy, the beam, the eyes and the rays (`dragon_render.rs:63`, `dragon_ray_count`) before any geometry is made.
   - `world_dragon_geometry` returns before touching the scratch when body + 2 × additive exceeds the room (`crates/sunrise-client-gameplay/src/game/interface/gui_entity.rs:563`).
   - The post-draw trim stays as a backstop for resource-pack model replacements.
   - Test: `a_world_draw_draws_the_ender_dragon_with_its_eyes_added`.
     - Data at `i32::MAX` draws the same geometry as tick 200, with 60 rays (`gui_entity.rs:1697`).
     - At rooms of 1 and need − 1 nothing is drawn, and the additive scratch keeps zero capacity. At exactly need, the dragon is drawn whole.
     - An existing client dragon at death time 205 draws its real 62 rays. Data at 205 draws 60 (`gui_entity.rs:1826`–`1839`).
2. **Additive reservations reach later callbacks.**
   - `SubmitRules` now records the frame's additive count when it is taken.
   - `SubmitRules::now` adds what was reserved since (`crates/sunrise-client-gameplay/src/game/modding/native_block_entity_draw.rs:300`). `entity_draw_rules` applies it to every renderer or layer under an enclosing world draw (`native_block_entity_draw.rs:2521`).
   - A rollback lowers the count, so released room comes back.
   - Test: `a_world_draw_keeps_the_draws_rules_through_a_registered_renderer_and_what_it_nests`.
     - A registered pig renderer nests the dragon. Then the pig's added layer submits a quad, with a budget of exactly the dragon plus its copies.
     - The layer is asked and its quad is refused. The dragon stays whole and its eyes are held (`gui_entity.rs:2353`).
     - Without the fix, the layer's quad is taken and the outer check drops the whole entity.
3. **Player equipment drawn once, by world light.**
   - The screen-only held and head path now runs only when `!in_world` (`gui_entity.rs:882`). In the world, the world route draws the items by the draw's light.
   - Test: `a_world_draw_draws_mobs_through_their_renderers_under_the_pose` (`gui_entity.rs:1400`–`1452`).
     - It now draws the local player through the public call, `ctx.entity(&GuiEntity::existing(player))`, at sky 12 / block 5, bare and then with a sword and a carved pumpkin.
     - The expected items come from `held_item_geometry` and `head_item_geometry` for the same standing copy. Each item's geometry occurs exactly once in the draw.
     - No vertex is full bright.
4. **No-mod hot path.**
   - The structural argument first:
     - Overlay suppression is now a field on the display copy (`Extra::no_overlay`, `crates/sunrise-sim/src/mobs.rs:590`), set only by `stand_still`. The thread-local and `without_overlay` are gone.
     - `body_overlay` and `red_overlay` read the field only after an overlay would apply (`crates/sunrise-client/src/mobs/render.rs:1444`, `:1454`). An unhurt, non-swelling mob reads nothing new. The swallowed block works the same way (`mob_blocks.rs:53`).
     - `living_draw_client.rs:182` takes the nested-draw mark only for a glowing entity. The `dropping_additive` wrapper around culling is gone (`living_draw_client.rs:432`).
     - A hidden span's additive quads are still hidden and released inside the existing hidden branch of `cull_entity_vertices` (`entity_culling/mod.rs:44`).
     - `dropping_additive` returns after one thread-local read when no quad is tagged (`native_block_entity_draw.rs:229`). Culling no longer calls `forget_nested_draws_from`, because a later entity reads only ranges past its own mark.
     - The constant per-frame enter and route remain (`game_client.rs:618`, `:1297`).
   - The scans that run only once a draw tagged a quad are out of line (`#[cold] #[inline(never)]`). An optimised timing of the stock entity pass matches base; see Verification.
5. **Build and dailies.**
   - The `Mob` id accesses use `m.core.id`.
   - The E0502 borrow is split (`native_block_entity_draw.rs:140`).
   - Two stale test setups are fixed:
     - With a connection, glowing comes from the server's set, so the test inserts into `remote.glowing`.
     - The kept-zombie block entity check runs with the renderer in its non-dragon mode.
   - All three daily rows pass at the head; see Verification.

## Rollup fixes

- Cache contract: `crates/sunrise-mod-vocab/src/host/draw.rs:746` and `docs/modding/src/how-to/client/model-drawing.md:556` now describe:
  - the 256-entry bound;
  - the 5-second real-time expiry;
  - the sweep and the flush at capacity;
  - the clear on level unload.
- The helper doc at `gui_entity.rs:578` says real time, not game time.
- Dragon docs: `draw.rs:775` and `model-drawing.md:575` say that data is capped at the server removal tick and that an existing dragon draws at its own death time.
- `GuiEntityError::Unavailable` rustdoc and its `Display` text now cover a destination that lacks the needed pass (`crates/sunrise-mod-vocab/src/client/gui_entity.rs:120`, `:137`).
- The stale "dragon's own age" comment on the stock beam call is removed.
- The header of the daily rows file describes the current three rows.

## Follow-ups (not in this PR)

- The dragon preflight can overcount. It counts the beam even when the beam sprite is missing, and it counts hidden or zero-scale model parts. It never undercounts, so the only effect is that a dragon is left out in a room it would just fit.
- `Extra::no_overlay` is a render-only flag that lives in `sunrise-sim`. It is never saved or sent. A client-side home for display-copy state would be cleaner.
- The PR body's test descriptions still need a refresh.

## Verification and gaps

Tests and clippy ran on a Linux VM with the 26.3 test resources, at `384ec93ff4eb5edb38c42bd43e0d305a2157ef4f`.

- Dailies, the exact rows from `tools/ci/ignored-tests/daily-sunrise-client-gameplay-world-entity-draw.txt`, run with `cargo test --locked -p sunrise-client-gameplay --lib -- --ignored --exact <3 rows>`:
  `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1136 filtered out; finished in 40.89s`
- `cargo test --locked -p sunrise-client-gameplay --lib -- gui_entity:: native_block_entity_draw:: mob_blocks:: dragon_render entity_culling`:
  `test result: ok. 61 passed; 0 failed; 23 ignored; 0 measured; 1055 filtered out; finished in 0.00s`
- `cargo test --locked -p sunrise-client-lib --lib -- mobs::render::tests`:
  `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 1025 filtered out; finished in 0.03s`
- Clippy 1.99.1 (`cargo +1.99.1 clippy`), with no allow:
  - `--locked -p sunrise-client-gameplay -p sunrise-sim -p sunrise-mod-vocab --all-targets -- -D warnings`: clean.
  - `--locked -p sunrise-client-lib --lib --tests -- -D warnings`: clean.
- Entity-pass timing, optimised build:
  - Setup:
    - A temporary, uncommitted test called `entity_geometry` for 200 unmodded mobs (zombie, cow, creeper, skeleton; 36,000 vertices).
    - Entity culling was `Synchronous`, and the build used the `fast` profile (release settings, no LTO, 16 codegen units).
    - Each run had 3 rounds of 500 samples after 50 warm-up frames. 3 runs alternated the builds, so each build has 9 rounds.
  - Before the last commit, head (`6b23ebf6df6faf52ed8018ffa8cccdb2d4c96df8`) was about 3.5% slower than base (`327dedb1bea23ec709c3878e675960a99b4d71bc`).
  - Bisect, head minus one piece each, measured in one session (median of 9 p50 rounds):

    | Build | p50 | vs base |
    |---|---|---|
    | base | 2923 µs | |
    | head | 3026 µs | +3.5% |
    | − per-frame routing (`game_client.rs`, the first-person `off`) | 2918 µs | −0.2% |
    | − glowing-only nested marks | 2931 µs | +0.3% |
    | − `Extra::no_overlay` | 3030 µs | +3.7% |
    | − culling and outline-only `dropping_additive` | 2941 µs | +0.6% |
    | − `red_overlay` in `mob_blocks`, outline filter | 3036 µs | +3.8% |
    | − all five | 2932 µs | +0.3% |

  - `size_of::<Mob>()` (4304) and `size_of::<Extra>()` (2760) are the same at base and head. The new field fits in existing padding.
  - Removing any one of three small pieces restores base, and the costs do not add up. So the cost was not the work itself, which is a thread-local read when no quad is tagged.
  - The cause was the inlined scan loops making the hot entity functions bigger. With the PR's code the optimiser built those functions worse.
  - Fix (`384ec93ff4eb5edb38c42bd43e0d305a2157ef4f`):
    - `hide_additive` and `dropping_additive` keep only the thread-local read inline. Their scans move to `#[cold] #[inline(never)]` helpers (`native_block_entity_draw.rs:188`, `:244`).
    - `AdditivePassRouted::enter` and `mark_entity_outline` are never inlined.
  - Re-measured in one session, 9 rounds each:

    | Build | p50 | p95 |
    |---|---|---|
    | base `327dedb1be` | 2916.4 µs | 2975.6 µs |
    | fixed head `384ec93ff4` | 2911.2 µs | 2968.9 µs |
    | previous head `6b23ebf6df` | 3042.7 µs | 3117.4 µs |

    The fixed head's p50 is −0.2% against base, and the round ranges overlap (base 2901–2931 µs, fixed head 2899–2977 µs).
  - The mechanism comes from the bisect, not from hardware counters, which the VM does not allow.
- Not run: a before/after timing for a nesting renderer (the base cannot nest), a GPU or pixel check, the full `pr_ready --quick` block, and Windows.
