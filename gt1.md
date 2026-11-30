Title: Mod API: let a mod stop and restart one block entity's ticker (`BlockEntityRef::set_ticking`)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** GT5u-style machines are idle most of the time. A block entity should cost nothing while idle and start ticking again when something changes (an item arrives, a neighbour updates), without a block-state change.

**Today:** a ticker can only be gated by block state (`BlockEntityTypeBuilder::ticker_when`). The port flips an `awake` state property on every sleep and wake, quietly (`KNOWN_SHAPE | SKIP_ON_PLACE`, no `CLIENTS`), which still writes the chunk section and costs a state lookup per flip.

**Ask:** `BlockEntityRef::set_ticking(bool)` (or equivalent) that removes and re-adds the block entity from the level's ticker list, as vanilla's `LevelChunk.updateBlockEntityTicker` does when a ticker becomes null or non-null.

**Found by:** our GregTech 5 Unofficial (GTNH) port. Confirmed on our local base of main `8207f6d6aa` (not re-checked on the newest main). The port has a workaround, so this is not urgent; we are not claiming it.
