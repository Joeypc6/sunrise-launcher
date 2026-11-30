Title: Mod API: a fake player's placement rotation can't differ from its yaw (`PlaneDirectionalPlaceContext.getRotation`)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** AE2's formation plane facing up or down places signs, banners and skulls. Java's `PlaneDirectionalPlaceContext` answers `getHorizontalDirection` NORTH but `getRotation` -90 for those planes.

**Today:** `placement_context` derives both from the placer's yaw (`PlacementSource::Player { yaw, .. }`), so they can't differ, and rotatable blocks placed from up or down planes face north.

**Ask:** an optional rotation override on the fake-player placement source, separate from yaw.

**Found by:** our ports; seen on Dev `ba1f24e` and main `d20e96bdbaf` (not re-checked on the newest main). We use a workaround and are not claiming this.
