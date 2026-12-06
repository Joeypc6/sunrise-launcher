> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Status and a scope question before I open the PR.

The fix is built and tested locally. A spawner or spawner minecart now makes the ender dragon with vanilla's `Mob` steps:
- the attempt's yaw;
- `mob_spawn_position_check`, or `checkSpawnObstruction` when no hook is set;
- `finalize_spawn` with `Spawner`, including `Mob.finalizeSpawn`'s follow-range triangle and handedness draws;
- the configured equipment;
- entity event 20.

It matches the spawner parity harness on 7,100 cases, 147 of them dragon spawns.

The open point is a second dragon. Sunrise keeps one `dragon` slot per level. It has about 255 non-test uses across server tick, End fight, parts and boss bar, persistence, LAN sync, mod API refs and the client. Real multi-dragon support is a 2,000+ line change, and it needs a decision on which dragon owns the End fight.

Vanilla only adds a second dragon when the first is outside the spawner's counted box and not in the way. In the other cases this branch already matches vanilla exactly (counted at the cap; skipped when in the way).

Two options:
1. Land this fix with a documented refusal at the add step while a dragon already exists, and file a separate tracking issue for multi-dragon support.
2. Keep dragon support out until multi-dragon storage exists.

Item 5 of the #7246 review asked to remove such a restriction or keep the dragon out, so I'd like a yes or no on option 1 before opening.
