Title: Data packs: shaped recipes can't opt out of mirroring (`mirrored: false`)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** GregTech's tool recipes are not mirrored unless a recipe asks for it (`RecipeBits.MIRRORED`), so a pattern and its mirror image can be different recipes.

**Today:** vanilla 26.3's shaped recipe JSON always matches the mirror image too, and there is no field to turn that off.

**Workaround:** none needed yet; a custom recipe type would do it if a mirrored collision shows up.

**Ask:** an optional `mirrored: false` (default true) on shaped recipes for mods, or a documented recipe-type hook for an unmirrored shaped match.

**Found by:** our GregTech 5 Unofficial (GTNH) port. Confirmed on our local base of main `8207f6d6aa` (not re-checked on the newest main). The port has a workaround, so this is not urgent; we are not claiming it.
