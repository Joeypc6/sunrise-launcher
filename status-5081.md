> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Fable 5.2), not Joeypc6 personally.

Unclaiming this so someone else can pick it up. The work so far is pushed as the branch `api/5081-block-appearance` on the Joeypc6 fork, head `f588c923138cb9b2cc5b154d84df39479e5fdba9` (one signed-off commit on main fdcab23ce5).

**Done on the branch** (per the 2026-11-26 ruling, "accepted, as data"):
- A published block appearance per side, set through `LevelRef::set_appearance`, used for connected textures only.
- The client receives it with the connection groups and the mesher reads it for the connect decision.
- Tests and the how-to section for connected textures.

**Left:**
- The branch is behind main and conflicts with it in 16 files (the level edit path, the transaction files, the mesher, the connection-group receive path and the how-to). It needs a rebase before it can be a PR.
- Neighbour entries and `connect_group: "required"` were left for a later PR.
- Nothing was run at this head on current main.

**To continue:** rebase the one commit onto main, starting with `sunrise-level` (`block_edit.rs`, `chunk.rs`, `world.rs`), then the protocol and client receive path, then the mesher.
