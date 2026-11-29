> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Title: parity(skulls): a head profile's skin patch fields are used as written, not as PlayerSkin.Patch decodes them

**What happens.** A skull draws its profile's `texture` patch from the raw NBT (`sunrise_level::profile_lookup::profile_texture_nbt`, read by `SkullSkin::of`). It takes any string there, including one that is not a valid resource id. It never reads `cape`, `elytra` or `model` through a codec.

**What vanilla 26.3 does.** `ResolvableProfile.FULL_CODEC` groups `PlayerSkin.Patch.MAP_CODEC`, and that codec reads four fields with strict `Codec.optionalFieldOf(String)`:
- `texture`, `cape` and `elytra` through `ClientAsset.ResourceTexture.CODEC`;
- `model` through `PlayerModelType.CODEC`.

A strict optional field keeps a partial value of `Optional.empty()` on an error (`OptionalFieldCodec.decode`: `setPartial(resultOrPartial())`), and `SkullBlockEntity.loadAdditional` keeps partial values (`TagValueInput.read`). So a bad patch field never drops the profile, but that field is dropped from it:
- `{name:"T",texture:"Not An Id!"}` is kept as a Dynamic profile with no `texture` patch;
- `{name:"T",texture:1}` and `{name:"T",model:"x"}` behave the same way.

Sunrise drops a non-string `texture` too. It still applies a string that is not a valid identifier, and it has no shared decode of the patch.

**Fix.** Decode the four patch fields as `PlayerSkin.Patch.MAP_CODEC` does, in the same single decode as the rest of the profile (`skull_profile_nbt`). Use that result in `SkullSkin::of`, and extend tools/test_skull_profile_parity.py to print the decoded patch.

Found while reviewing #7116 (fixes #7106).
