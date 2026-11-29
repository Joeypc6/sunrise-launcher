# Powah on Sunrise: where the server tick goes (2026-11-29)

Powah (an energy mod: generators, cells, cables) ported to Sunrise's native mod API. Base: Sunrise main 8207f6d6aa
(Rollup 264) + the #6984 tick fix, release build, Windows x86_64, integrated server, single player.

## The scene

At one spot in a fresh world, on a stone floor:
- 8 lines of: creative energy cell -> 16 cables -> basic energy cell (128 cables, 8 creative + 8 basic cells);
- 8 solar panels and 8 furnators (coal) standing alone, without neighbours;
- 1 energizing orb.

161 Powah block entities in all. Each tick, every creative cell and every basic cell pushes energy into the cable
beside it through the ENERGY block capability (`LevelRef::capability` + `host.transaction` + `move_energy`). The
cable hands the insert on to the cell at the far end (one capability lookup + one insert). Cables themselves don't
tick (an idle cable returns at once).

## Captures (server side; this Windows build records no server CPU samples, even with `--threads all`)

- `with-161-powah-blocks.hzperf`: MSPT 5.6, `tick_block_entities` 1.7 ms/tick.
- `without-powah-blocks.hzperf`: the same world 5 s later with the 161 blocks removed: MSPT 4.2,
  `tick_block_entities` 0.1 ms/tick.

Both runs also had an in-mod probe on (below), which adds its own timer calls (~0.1-0.2 ms).

## The split (in-mod probe: `Instant` around each step, per server tick, 200-tick average)

```
hook_total               1610 us  161 calls  10.0 us each   (every Powah block entity tick)
  idle_check              117 us  161 calls   0.73 us       (the cables return here)
  fields_copy+tick        444 us   33 calls  13.5 us        (copy the BE's data out and back: ~7 us of host view
                                                             reads/writes + 6.5 us of Powah's own tick logic)
  run_job (energy moves) 1025 us   33 calls  31.0 us
    give_by_sides         499 us   32 calls  15.6 us
      host transaction    398 us   16 calls  24.9 us each   <- host.transaction(move_energy(from, to)), which includes:
        route (Powah)     127 us   16 calls   7.9 us        (the cable's insert: network lookup + 1 capability
                                                             lookup + 1 sink insert of 0.37 us)
    charge_slots          364 us   32 calls  11.4 us        (Powah: charging the item slots; mostly empty; ours to fix)
host capability ENERGY    236 us  101 calls   2.34 us each  <- LevelRef::capability(ENERGY, pos, side)
```

## What looks like the host

1. **`LevelRef::capability(ENERGY)`: ~2.3-3.0 us per lookup** (101 lookups a tick = 0.24-0.30 ms). Java's
   `getCapability` on a block entity is a field read plus a lazy optional, well under 0.1 us.
2. **One energy transfer in a transaction: ~17 us of host overhead** (24.9 us per move minus the 7.9 us of mod code
   inside it: the route and its own lookup). `move_energy` simulates the extract and the insert, then commits, so one
   transfer is several handler calls across the mod boundary plus the transaction's open and commit.
   16 transfers a tick = 0.4-0.5 ms, i.e. about 25-30 us per vanilla-like push.
3. Block entity view copy and write back: ~7 us per ticking machine (the BE's compound copied out of the view and
   changed keys written back).

## Minimal repro

One source pushing to one sink per tick through the ENERGY capability: a creative cell next to a cable next to a
basic cell (one of the 8 lines above). Each push costs ~2.3 us per capability lookup (2 per push: source's own
handler and the neighbour's) and ~25 us per `host.transaction(move_energy)`. N sources -> N x ~30 us per tick. With
the modpack budget of 0.1 ms per mod per tick, that allows about 3 pushes a tick.

## Idle block entities

A ticking Powah block entity whose hook returns at once (the idle cables): 0.73 us inside the hook. The A/B delta
of `tick_block_entities` minus `hook_total` was near zero, so the engine's per-BE dispatch didn't show up as a
separate cost here.
