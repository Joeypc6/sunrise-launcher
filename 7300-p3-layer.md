> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**The same constraint applies to (3).** A platform crate holding the `sunrise-mods.txt` format can't be used by the engine either: the engine's readers are engine crates, today `sunrise-mod-package`'s `mod_list`.
- **Recommended:** the `ctl` crate itself is platform layer. Platform may depend on engine, so it uses `sunrise-control` and the existing `mod_list` parser directly, with no move and no second reader. Only the in-game mod is Sunrise layer, and it reaches the transport through the re-export in option 1.
