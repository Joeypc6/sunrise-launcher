> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Design proposal for the **accessory slots (Curios equivalent)** part only; that's all we've claimed. Player animation and GeckoLib stay open. It follows the shape in the issue body; nothing is built yet, and we'd like the shape agreed before we start.

**Proposed shape**

- **Package:** a first-party `curios` trait mod, so `[dependencies] curios = "^1"` and ported manifests map 1:1. The engine only gains general hooks/host methods.
- **Slot types as data:** `data/<ns>/curios/slots/*.json` and `curios/entities/*.json` with the Java field names (`size`, `operation`, `order`, `icon`, `add_cosmetic`, `render_toggle`, `drop_rule`, ...), plus `curios:<slot>` item tags. A mod API adds slot types at register time and resizes them at run time with id-keyed permanent/transient modifiers, like attribute modifiers.
- **Storage and sync:** one persisted, synced player attachment `curios:inventory`, keyed by slot id (never by ordinal). Shrunk or vanished slot types move their stacks to an overflow list that's handed back to the player, never deleted. The server is authoritative; clients and LAN guests learn slots and contents through the normal attachment sync (player + trackers, re-sent on tracking start).
- **Menus:** a dedicated accessories screen (a blockless mod menu) opened from a button on the inventory screen (`screen_init_post`) and a key mapping. Its slots come from a new general **attachment-backed slot group** for mod menus, built the way #7130's `player_equipment` group is (server rules, client prediction, LAN). Any mod menu could then show accessory slots too.
- **API:** per-item `can_equip`/`can_unequip`, `on_equip`/`on_unequip` (only when the item really changes), `tick`, `attribute_modifiers` (applied as transient modifiers on the player's real attributes) and `drop_rule`, plus an `accessory_change` hook for other mods.
- **Vanilla rules:** with `keep_inventory` off, stacks join `native_living_drops`. With it on, they move to the new player in `player_clone`. The attachment isn't `copy_on_death`, so a stack is either dropped or kept, never both. Curse of Vanishing destroys on death, and Curse of Binding blocks removal outside creative.
- **Rendering:** an optional per-item renderer, none by default. It's drawn by one player layer through `native_register_entity_layers` + `EntityRenderAttachments`.

**Decisions we need from you**

1. **Ownership:** the issue asks that nobody claim or split it. Are you OK with us building only the accessory-slots part to this shape, with you reviewing? If not, we'll wait and stick to consuming the API.
2. **Content fence:** may any package add to `data/curios/tags/item/*` (declared like the `sunrise:` extension tags), or should the tags be renamed (e.g. `sunrise:accessory/<slot>`)?
3. **Engine addition:** is a general attachment-backed, open-time-sized slot group in mod menus the right gap to fill, rather than new `SetEquipment` ordinals or engine-level equipment slots?
4. **Packaging before bundled sources land:** fine to ship `curios` as an ordinary registry mod with that id until the resolver supports bundled sources?

Smaller open points we'll settle in review unless you have a view: whether trackers should get only the render-relevant stacks (attachments have no per-recipient filter today), whether non-player entities are in scope, and whether all three player render paths already run the entity layer chain.
