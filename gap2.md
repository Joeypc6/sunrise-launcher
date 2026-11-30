Title: Mod API: an effect tick can't change the world (`MobEffect.applyEffectTick` with the server level)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

**Need:** Blood Magic's Fire Fuse (explode), Soft Fall (fall distance) and Sacrificial Lamb (AI goals) act from the effect tick, as vanilla's `MobEffect.applyEffectTick(ServerLevel, LivingEntity, amplifier)` allows.

**Today:** `apply_effect_tick` lends a read-only host and queues only heal, hurt, exhaustion and eat.

**Workaround:** the effects act from `entity_tick_post` for the entities `on_effect_added` reported.

**Ask:** a server host (level writes, explosions, entity data) in `apply_effect_tick`, matching vanilla's signature.

**Found by:** our ports; seen on Dev `ba1f24e` and main `d20e96bdbaf` (not re-checked on the newest main). We use a workaround and are not claiming this.
