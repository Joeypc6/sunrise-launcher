> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Thanks, all accepted as ruled. What that changes in the plan:

- **One move PR**, with the primitives inside it. The body is laid out by the design's sections. #7278's tools (§5) come in a later PR, and so do the test runner, waits and capture (§6–8).
- **The 22 E commands leave the agent surface** and move onto the typed `Driver`, run by a dev binary built in the release profile with mods on. `sunrise-official` gets no socket. `status` keeps its game-state fields, and only the census fields move. We'll tell the launcher side that `game_*` loses those tools.
- **The transport stays in one neutral crate.** `Server`, `serve`, `connect` and `Stream` are shared with `loading_server.rs` and the dedicated endpoint, and the mod uses them. Its layer has to be one a Sunrise-layer mod may depend on (`sunrise-sim` is engine in `tools/layers.json`); the next comment proposes it.
- **No engine code names the mod.** The No AI migration runs in the mod's `client_setup`. The companion and the launcher read the generic mod-switch file.
- **Dropped:** `world_snapshot` (we use `save-all` then a copy), input provenance (agent and user only), the log tap and `narration_recent` (deferred). §0/§4 listed `lan` as both T and N; that is fixed, and `lan open/close` uses `publish_world`.

The next comment asks for a ruling on each primitive, with its exact shape, before any of them is written.
