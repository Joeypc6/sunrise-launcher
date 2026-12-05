> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: bug(modding): a poisoned mod's block entity still gets its `block_entities.tick` after-slot

## What happens

When a mod's `block_entity_tick` panics, the dispatch poisons that mod's listener for the session, and its later block entities are no longer ticked. `tick_bound_mod_block_entity_loaded` (`crates/sunrise-gameplay/src/game/native_hooks/block_entity_tick_server.rs`) still returns `true` for them, because it reports that the host dispatched, not that a listener ran. So `block_entities.tick` calls every `[[native.loop]]` slot's `after` for an entry whose ticker did not run.

Repro, from `bound_tests::a_panicking_ticker_is_isolated_and_the_pass_goes_on`: block entities A, B and C of one mod, and B's tick panics. `seen` is `[1, 2]`, and an `after` slot records `[A, B, C]`.

This is on main as well (`tick_mod_block_entity_loaded` behaves the same). The perf PR for #7288 leaves it alone and pins only `[A, B]`.

## Expected

`BlockEntityTickSlot::after` says it is "not called if its tick was skipped", and a mod that is off already gets no after-slot (its owner check returns `false`). A block entity whose only ticker is poisoned should be treated the same way: no after-slot, or at least a documented choice.

## Options

- Make the host return `false` when no unpoisoned listener of the type ran. The dispatch would then have to report whether a listener ran.
- Or document that `after` follows the host's dispatch, not whether the mod's code ran.
