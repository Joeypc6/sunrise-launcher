> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: refactor(profiles): one PROPERTY_MAP and UUIDUtil.CODEC decoder for item components and JSON text profiles too

**What happens.** Since #7116, two decoders in `sunrise_level::profile_lookup` are shared by the skull block entity and the mod text profile decode (`native_text_nbt/profile.rs`, `uuid` in `native_text_nbt.rs`):
- `property_map_nbt`, which is `ExtraCodecs.PROPERTY_MAP` with DataFixerUpper's partial values;
- `uuid_codec_nbt`, which is `UUIDUtil.CODEC`.

Two other paths still decode the same codecs on their own:
- `crates/sunrise-world/src/component_value/source.rs`: `profile` (the `minecraft:profile` item component) has its own NBT map/list/empty-typed-array `PROPERTY_MAP` decode and its own UUID int-stream decode (`integer_list`). It refuses any error whole.
- `crates/sunrise-sim/src/api_text.rs`: `profile` decodes `PROPERTY_MAP` on JSON for text components.

**Why it matters.** Each copy has to follow the same rules:
- the 16-property limit;
- the `ExtraCodecs.PROPERTY` lengths (64 / 32767 / 1024);
- the strict signature field;
- empty typed arrays read as empty lists;
- the 4-int UUID.

These copies have drifted before, which is what #7106 was.

**Fix.**
- Move one NBT decoder for each codec to a crate both sides can use. `sunrise-level` depends on `sunrise-world`, so the shared decoder has to move down into `sunrise-world`, or lower.
- Call it from the component decode, keeping that path's "accept only a whole result" rule through the decoder's `complete` flag.
- Have the JSON text decode use the same rules, through a shared JSON form or a test that compares the two forms.

Found while reviewing #7116 (fixes #7106).
