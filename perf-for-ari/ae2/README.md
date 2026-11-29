# AE2 on Sunrise: per-block-entity tick cost (2000 idle blocks per kind)

Sunrise pin `54595dff31` (main 8207f6d6aa, rollup 264), release build, Windows x86_64, integrated server, offscreen
client, muted. One fresh world.

## Method

- 2000 blocks of a kind fill a 20 × 10 × 10 box at y 200-209; the player hovers above in spectator.
- Peaceful, frozen day, `random_tick_speed 0`.
- Each case: 60 ticks to settle, then a 15 s server capture (`sunrise-ctl profile server start --seconds 15
  --threads all`) and three `/tick query` averages (100 ticks each).
- The box goes back to air between cases.
- AE2's own time comes from its built-in self-timer (only with `AE2_PERF` set): every AE2 hook is timed, in
  ms per tick.

## Results

| Case | MSPT (3 × `/tick query`) | `tick_block_entities` span | AE2's own hook time |
|---|---|---|---|
| Air (`air-2000-none.hzperf`) | 5.0 / 3.8 / 4.7, later 4.2 / 4.0 / 3.6 | ~0 | 0.05 ms (level hooks only) |
| `minecraft:furnace` × 2000 | 4.1 / 4.3 / 4.1 | — | — |
| `ae2:sky_stone_chest` × 2000 (`ae2-sky-stone-chest-x2000.hzperf`) | 10.9 / 11.0 / 10.2 | 6.6 ms/tick | 5.05 ms: field copy 1.13, the chest's tick 1.88, the rest lookups |
| `ae2:energy_cell` × 2000 (`ae2-energy-cell-x2000.hzperf`) | 28.3 / 28.7 / 28.2 | — | 23.4 ms: network pass 10.8, block entity ticks 12.6 (10.7 of it one comparator walk) |

## Reading

- **Host dispatch per ticking mod block entity:** 6.6 − 5.05 = about 1.55 ms for 2000. That is about 0.78 µs each
  per tick. Vanilla furnaces cost about 0.
- **AE2's own work is most of it.** In the chest case that is the block entity's field copy (0.56 µs each), the
  chest's tick (0.94 µs) and lookups in the hook. Java's sky chest has no server ticker at all.
- **Energy cells are AE2-side, quadratic.**
  - Every energy cell's comparator reading walked the whole grid's capacity; so did the network pass's per-cell
    looks.
  - Fixed after these captures: capacity is cached per power root.
- The server-side captures have span trees but no CPU samples ("captured without them"), so there is no
  flame graph.

## What AE2 changed after these captures

- Sky stone chests have no server ticker (the lid follows opens and closes; the comparator reads the container).
- Grid capacity is cached.
- Idle devices sleep until a known tick (a TickRates-like scheduler).
