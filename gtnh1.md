Title: Content mods: minecart entity templates (rideable, chest, hopper, furnace, TNT) for mod carts
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## Need

GT New Horizons carts are mod entity types that run on rails as vanilla minecarts do:

- Railcraft: tank cart, anchor carts, locomotives (self-propelled), cargo, work and TNT carts, linked trains.
- Steve's Carts 2 (SC2): a modular cart that rides rails, carries inventories and tanks, and moves itself.
- IronChestMinecarts and IronTankMinecarts: a minecart that carries a mod chest or tank.

In Java these extend `AbstractMinecart` (`AbstractMinecartContainer` for the chest kind, the `MinecartFurnace` push for locomotives). NeoForge carries them with `IMinecartExtension` (`canUseRail`, `getMaxSpeedWithRail`, `moveMinecartOnRail`, `isPoweredCart`). Rail riding, rail snapping, slopes, coupling, collisions between carts, the drop on break and the client's minecart smoothing all come from that class.

## Today (main 826b327b6c)

- `crates/sunrise-mod-package/src/content.rs`: `ENTITY_TEMPLATES` lists `minecraft:snowball` plus eight living mobs. A mod entity type can't copy any minecart.
- The rail side exists: `rail_direction`, `rail_valid_shape`, `rail_flexible`, `rail_can_make_slopes` and `minecart_pass` hooks (`crates/sunrise-mod-vocab/src/hooks/`), plus open #5075 and #5467 (a rail setting a cart's speed). They act on vanilla carts only, because no mod cart can exist.
- #312 asks for mod entity types in general and names "minecart-like vehicles". #6131 does the same narrow work for projectiles (arrow, returning thrown item, fishing hook). This issue is the minecart part of #312.

## Ask

Accept vanilla minecart types as entity templates, as #6131 does for projectiles:

1. `minecraft:minecart` (rideable), `minecraft:chest_minecart` and `minecraft:hopper_minecart` (container carts whose container a mod can size or replace with its own menu and capability), `minecraft:furnace_minecart` (a self-pushing cart whose push a mod drives) and `minecraft:tnt_minecart`.
2. A mod cart keeps its own model, texture, drop item (`getDropItem` / `getPickResult`) and its saved data. An `EntityPart` can read and set the cart's velocity and rail state each tick, matching `IMinecartExtension` (max speed on a rail, whether it is powered, whether it may use a rail).
3. The rail hooks above apply to mod carts as they do to vanilla ones.
