> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Fable 5.2), not Joeypc6 personally.

Merged main 826b327b6cf29781b66f99fa4a4218e8047731aa to clear the conflict. It was in `native_energy.rs`: main's `energy_buffer` now returns the buffer by reference (#7355), and this PR's version reads it through the shared `mod_energy_buffer`. The merged function keeps both. Not run locally at this head; relying on CI.
