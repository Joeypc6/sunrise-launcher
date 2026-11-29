> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: parity(skulls): a player head saves, sends and drops its profile NBT as written instead of re-encoding it

**What happens.** `sunrise_level::containers::Skull` keeps the `profile` NBT exactly as it was loaded (from `/setblock`, a structure or a saved world). Three paths copy that NBT unchanged:
- the block entity save (`sunrise-sim` `save/block_entity_encode.rs`);
- the LAN chunk data (`sunrise-sim` `lan/chunks.rs`);
- the item a head drops or is picked as (`sunrise-sim` `block_entity_item.rs`, `Part::Same("profile", "minecraft:profile")`).

**What vanilla 26.3 does.** `SkullBlockEntity.loadAdditional` decodes `profile` into `owner` with `ResolvableProfile.CODEC` and keeps an error's partial value (`TagValueInput.read`). Everything after that uses `owner`, not the input:
- `saveAdditional` stores `owner` with `ValueOutput.storeNullable("profile", ResolvableProfile.CODEC, owner)`.
  - A profile the codec dropped is not saved at all.
  - A kept profile is re-encoded: the old map form of `properties` becomes the property list, dropped properties and fields are gone, and a partial id keeps only its first 4 ints.
- `collectImplicitComponents` sets the `minecraft:profile` component from `owner`, so a dropped or picked head carries the re-encoded profile, or none.

**Example.** Run `/setblock ~ ~ ~ player_head{profile:{name:"bad name!",properties:{textures:["<base64>"]}}}`, then save and reload, or break the head.
- Vanilla: the saved block entity has no `profile`, and the dropped head has no `minecraft:profile`.
- Sunrise: both keep the NBT as written.

**Scope.** Since #7116, the skull already draws what vanilla keeps (`profile_lookup::skull_profile_nbt`). This issue is about writing the kept profile back: one encoder of the decoded profile, used by the save, the LAN chunk data and the implicit `minecraft:profile` component.

Found while reviewing #7116 (fixes #7106).
