> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: A mod's world fluid listed in `minecraft:water` doesn't match worldgen fluid predicates or survival rules (its mask is 0)

## What happens

A mod registers a world fluid (`data/<mod>/sunrise/fluid/creosote.json` with `"world": {}`) and lists it in a fluid tag, for example `minecraft:water`. Since #7373 the tag loads with the mod fluid in it. But the fluid still matches nothing that reads the tag in world generation:

- `matching_fluids` predicates and fluid holder sets (`crates/sunrise-world/src/worldgen/fluid_predicate.rs`: `with_resolved_tags` ORs `FluidKind::mask()`, `entry` and `tag` return the mask's bits);
- worldgen block survival (`generator_blocks.rs` -> `block_survival.rs`: `fluid_tag` ORs `FluidKind::mask()`).

`FluidKind::mask` (`crates/sunrise-world/src/fluid.rs`) is `1 << vanilla_index`, and a mod fluid has no vanilla index, so its mask is 0 and it is "in no vanilla fluid tag" (the doc comment says so). Entity physics that reads the same masks treats it the same way.

## Expected

As vanilla 26.3: a fluid state matches a fluid tag or holder set when its fluid is in it, whichever mod registered the fluid.

## Vanilla reference

- `MatchingFluidsPredicate.test(BlockState)` is `state.getFluidState().is(this.fluids)`, a `HolderSet<Fluid>` membership test on the fluid's holder, so a mod fluid in `minecraft:water` matches.
- `TagLoader` builds fluid tags over every fluid in `Registries.FLUID`, mods' included (the loader side is fixed by #7373).

## Related

- #7373 (the tag loader now resolves mod fluids).
