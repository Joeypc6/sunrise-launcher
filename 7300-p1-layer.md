> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**P1 can't sit at the platform layer as accepted.** After the move, the transport's remaining users are engine crates:
- the dedicated endpoint (`sunrise-gameplay`'s `loading_server.rs`);
- `sunrise-gameplay-common` (the shared `control` field, `--control-socket`'s path checks);
- `sunrise-sim`.

The engine may not depend on the platform, and a new `allowed` entry fails CI (docs/layers.md). The mod is Sunrise layer, so it can't depend on an engine crate either.

Two ways out:
1. **Recommended.** `sunrise-control` is an engine crate (portable, std + `serde_json` + `getrandom` + `sunrise-server-files`), and `sunrise-mod-api` re-exports its transport items: `Server`, `Request`, `connect`, `Stream`, `default_path` and `check_path`. That is a platform → engine edge, which is allowed. It carries bytes only; the line protocol and its commands stay private to the mod, so it's not a control-line seam. It gets a change note like any other export.
2. Move the dedicated endpoint into `sunrise-server` (Sunrise layer) so no engine crate uses the transport, and make `sunrise-control` platform. That is a much larger change in a PR that is already large.

The engine side is built as option 1 for now. Only the mod's dependency path waits on this ruling.
