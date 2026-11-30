Title: Mod API: cancel or reschedule a scheduled block tick, and reach `schedule_task` from block hooks
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** GTStructureLib re-checks a multiblock's structure every 20 ticks (MTECokeOven). One scheduled block tick per block would carry it.

**Today:** there is one scheduled tick per block and position, the working machine's completion tick already holds it, a scheduled tick can't be cancelled or moved, and block hooks have no `ServerHost` for `schedule_task`.

**Workaround:** a `level_tick_post` hook runs the due structure checks (one compare per tick).

**Ask:** a `LevelTicksHost` cancel or reschedule ("keep the earlier" like vanilla's `LevelTicks.schedule` ordering), or `schedule_task` from block hooks.

**Found by:** our GregTech 5 Unofficial (GTNH) port. Confirmed on our local base of main `8207f6d6aa` (not re-checked on the newest main). The port has a workaround, so this is not urgent; we are not claiming it.
