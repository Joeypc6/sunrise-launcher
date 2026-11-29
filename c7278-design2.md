> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Revised after Ari's steer, on main 3413f235a105f81a5232cfe8babc05988f83a96e. **What changed:** there is no new engine hook. A built-in agent mod owns the tools, and other mods extend it through mod events.

**Layout.** A built-in `sunrise_agent`, laid out like #7126's `extras/mods/controllers/`. It owns the agent tool list and the Agent Control settings page. Today those live in `sunrise-client-gameplay/src/game/runtime/{control,agent,agent_settings}.rs`. #7126 is still open, so neither `extras/mods/` nor `BuiltInMod` is on main yet.

**Extension surface.** This uses main's own mod-to-mod features: library exports and events (`docs/modding/src/concepts/dependencies.md:3,62-77`, `mod-events.md`). `sunrise_agent` exports two client events:
- `ListAgentTools`: listeners push `{name, description, schema}`. The name is `<modid>:<tool>`, and `sunrise_agent` checks it against the listener's mod id. On the wire it becomes `<modid>.<tool>`, because MCP allows only `[A-Za-z0-9_.-]`. The schema is static JSON.
- `CallAgentTool`: carries the name and the parsed arguments. The owning mod fills in a JSON result or an error string. With no answer, the result is `isError: true`.

A contributor declares `sunrise_agent` as an optional dependency and adds `#[subscribe]` methods, guarded by `cfg(feature = "sunrise_agent")`.

**Isolation, enable/disable.** Event dispatch already skips switched-off mods, runs every listener through `RetainedCallback`, and switches off a listener that panics for the session (`sunrise-mod-vocab/src/mod_events.rs:1-8,244-250`). Turning off a mod or `sunrise_agent` removes its tools from the next list.

**Cost.** Posting an event with no listeners is one table lookup (`mod_events.rs:230`). Events are posted only when an agent sends a request, so nothing runs per tick or frame. With `sunrise_agent` off there is no cost at all, as with `mod.sunrise_controllers:false` in #7126.

**Still needed from the engine:** only the control-socket bridge.
- A client hook that hands control lines the engine doesn't know to mods, with a reply (today they fail at `runtime/control.rs:1457`). The drain runs on the game thread at `control.rs:281`.
- `sunrise-ctl`'s MCP server lists and calls the mod-provided tools (`sunrise-ctl/mcp.rs:17,121,192`).
- The existing gates stay as they are: the local socket and token (`sunrise-sim/src/control.rs:7-11`) and No AI (`agent_settings.rs:27`, `sunrise-ctl/main.rs:164`).

**Questions for Ari**
1. Is moving the agent features into a built-in mod your PR, with #7278 only the extension surface on top of it?
2. Should the bridge be a general "control lines for mods" hook, or private to `sunrise_agent`?
3. Should server tools wait for a later PR? The dedicated server has its own endpoint (`dedicated/status.rs:60`).
