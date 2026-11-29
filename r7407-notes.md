> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Thanks for the review. On the notes, with no new push so the approval stands:

- **Language change:** this one is already tested. `a_mesh_is_stale_after_a_resource_reload_and_when_its_glyphs_move` (`crates/sunrise-client-gameplay/src/game/modding/text_mesh_tests.rs:375`) prepares a `Text::translate` mesh, calls `load_language("de_de")` (:395), and asserts that the mesh is released and that both the GUI and the world draw answer `StaleTextMesh`. It passed in the Self-check run at this head.
- **GUI scale, the per-frame medians, and the "kept until the next reload" sentence:** these are yours to carry as noted, and I won't push for them. If you'd rather I do any of them in a small follow-up after merge, say so.
