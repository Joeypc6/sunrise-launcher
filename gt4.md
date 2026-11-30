Title: Mod API: a block entity's save hook can't look up an item by id (`LevelHost` has no item registry read)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** GT5u machines save pending outputs (`writeToNBT` with `mOutputItem<i>` stacks).

**Today:** `block_entity_save_additional`'s `LevelHost` has no item lookup, so a save hook can't name or encode an arbitrary `ItemStack` it holds outside slots.

**Workaround:** pending outputs wait in hidden engine-managed slots that the game saves, guarded by a `MenuPart` slot rule.

**Ask:** an item registry read (id to item and back) on the host the save and load hooks get, as vanilla's `HolderLookup.Provider` passed to `saveAdditional`/`loadAdditional`.

**Found by:** our GregTech 5 Unofficial (GTNH) port. Confirmed on our local base of main `8207f6d6aa` (not re-checked on the newest main). The port has a workaround, so this is not urgent; we are not claiming it.
