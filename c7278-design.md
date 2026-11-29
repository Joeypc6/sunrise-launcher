> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Design sketch before any code (main 3413f235a105f81a5232cfe8babc05988f83a96e); steer here.

**1. Registration.** A Sunrise-only collect hook `register_agent_tools`, shaped like `register_client_commands` (`crates/sunrise-mod-vocab/src/hooks/register_client_commands.rs:16-28`: `contract = "collect"`, `answered_by = "mod"`), so each entry arrives as `Answered<AgentToolRegistration>` with its mod id. `AgentTool::new("scan", description, schema).executes(|host, args| ...)`, where the handler is `Fn(&mut dyn ClientHost, &serde_json::Value) -> Result<serde_json::Value, String>` (`serde_json` is already re-exported, `exports/serde_json.rs:1`). The schema is static, checked at collection (`type: "object"`, as `sunrise-ctl/mcp.rs:272` tests the built-ins). A server twin (`ServerHost`) fits the dedicated endpoint (`dedicated/status.rs:60`). The name is `<modid>:<tool>`, and on the wire it is `<modid>.<tool>`: MCP allows `[A-Za-z0-9_.-]`, mod ids are `[a-z0-9_]{1,64}` (`sunrise-mod-package/src/manifest.rs:565`), and no built-in name has a dot.

**2. List and call.** The MCP server runs inside `sunrise-ctl`, and its list is static (`mcp.rs:17`). Two control lines are added: `mod-tools` (returns the list) and `mod-tool NAME JSON` (makes a call). The game answers them on its own thread between frames (`runtime/control.rs:281`, `control_command_inner` at `:488`), and `hello` gets an `agent-tools` feature (`:23`). `tools()` appends the game's list, and `call_tool` (`mcp.rs:121`) forwards a dotted name. Entries are collected on the first `mod-tools` request and kept, and each is wrapped in `RetainedCallback` (`sunrise-mod-vocab/src/runtime/retained.rs:23`). A list or call checks `enabled()` (`:53`), so a disabled mod's tools leave the list at once (`set_mod_enabled`, `runtime.rs:885`). Clients see that within `LIST_TTL_MS` (`sunrise-mcp/src/lib.rs:104`).

**3. Errors.** The handler runs through `RetainedCallback::call` (`retained.rs:77`): a panic is caught, reported once and poisons that tool. A panic, an `Err` or a disabled mod each becomes `isError: true`, the shape `mcp.rs:205` already returns. Replies are capped by the socket's 16 MiB `MAX_LINE` (`sunrise-sim/src/control.rs:428`). A handler on the game thread can't be preempted; `sunrise-ctl --timeout` bounds the wait.

**4. Cost.** None per tick or frame. Nothing is collected until an agent sends `mod-tools`, and without a control socket nothing runs (`AGENTS.md:115`). Once a mod registers: one `Vec` built once, and per call one JSON parse and one handler call.

**5. Security.** The same gate as built-in tools: the socket is local and private with a token on TCP (`control.rs:7-11`), it never opens under No AI (`agent_settings.rs:27`), and `sunrise-ctl` refuses under No AI (`sunrise-ctl/main.rs:164`). A client tool gets only `ClientHost`, so the server stays authoritative. A server tool needs the server's API token.

**Open questions**
1. Client only first, or the server twin in the same PR? The integrated server has no endpoint.
2. Should `--paced` treat tools with `readOnlyHint` as still?
3. Should a slow handler be logged (and above what threshold), or is the client's timeout enough?
