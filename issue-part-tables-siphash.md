> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: perf(modding): per-tick part lookups still SipHash string ids (entities, blocks, items), and the client mod tick reads its row twice

## What happens

The keyed part hooks find their parts in `HookParts` (`crates/sunrise-mod-vocab/src/parts/shared.rs`). Except `block_entity_kinds`, which the #7288 PR changes to an `FxHashMap`, its tables are std `HashMap<Box<str>, _>`: `blocks`, `block_entities`, `items`, `menus`, `effects`, `fluids` and `entities`. Each dispatch therefore SipHashes the id string. `entities` is read for every ticking entity of a type a mod has parts on (`general_entity_tick`), so the cost grows with the entity count, as the block entity one did.

On the client, the ticker pass now reads each slot and block entity once (`live_entity`, in the #7288 PR). `client_tick_mod_block_entity` (`crates/sunrise-client-gameplay/src/game/native_hooks/block_entity_client_tick_client.rs`) then reads the block entity and its generation again to get the numeric type.

## Expected

- The part tables read on per-tick paths use the Fx hasher, or better, a slice bound per registered key, so no string is hashed per call.
- The client mod tick takes the numeric type from the pass's read, as the server's `BoundModTick` does.

## Notes

- The ids are the mods' registered ones, so the Fx hasher's lack of DoS resistance doesn't matter here.
- `attached` already takes any hasher, so a table can switch on its own.
