# Sunny Evolution: per-block-entity cost captures

Sunrise main 8207f6d6aa (Rollup 264) plus the #6984 tick fix (pin 54595dff31). Windows, NVIDIA, offscreen client at
3840 x 2160, single player, creative, peaceful, no mob spawning, day locked. The AFK frame limit was off
(`inactivityFpsLimit: minimized`). Each capture is a 30 s `sunrise-ctl profile start --seconds 30`, both sides, taken
standing still. All three runs are the same world and the same spot.

| File | What |
|---|---|
| `01-no-mod.hzperf` | GuideME and Jade only (no Sunny Evolution), a stone floor at the test spot |
| `02-mod-no-blocks.hzperf` | the same plus Sunny Evolution, no Sunny Evolution blocks placed |
| `03-mod-46-idle-blocks.hzperf` | the same plus 46 idle Sunny Evolution block entities (one of each type) in view |

Read them with `python mspt.py --spans <file>` (per-span ms per tick/frame from the SpanSummary field; no viewer needed)
or `python mspt.py <file>` (MSPT and frame times from the health samples).

## What changes between 02 and 03 (46 idle block entities)

| Span | 02 | 03 | Per block |
|---|---|---|---|
| server `tick_block_entities` | 0.351 ms/tick | 0.611 ms/tick | about 5.7 µs |
| server `mods_server_tick_start` + `_end` (our global hooks) | 0.033 | 0.058 | - |
| client `eg_block_entities` | 0.037 ms/frame | 0.261 ms/frame | about 4.9 µs |

These captures come from the build before the second optimisation pass. In that build the idle tickers already return
after one cheap read of their data, and the block entity renderers return early or draw only small geometry. These
captures hold no CPU samples (no SampleProfile field), so they can't split our code from the engine's dispatch. The
empty-BE repro below measures the engine's side directly.

## Empty block entity repro

A minimal mod (`becostrepro`) with three block types whose hooks are empty: `tick_only` (empty server ticker),
`render_only` (empty `block_entity_submit`), and `both`. Each kind is placed 100 times (10 x 10) in view, with vanilla
controls of 100 furnaces and 100 chests. There is one 20 s capture per case. If an empty native ticker or renderer
still costs microseconds per block, that cost is the engine's dispatch.

## Empty block entity repro: results

`repro-mod/` holds the repro mod (`src/lib.rs`, empty hooks only) and `measure.sh`. Same machine and settings; a new
world with only this mod. Each case is 100 blocks (10 x 10) in view, and one 20 s capture per case. Spans are in ms
per frame (client) or per tick (server); the deltas are against "none".

| Capture | Case | Client `eg_block_entities` | Per block | Server `tick_block_entities` |
|---|---|---|---|---|
| `04-repro-none` | no blocks | 0.332 | - | 0.688 |
| `05-repro-tick_only` | mod block entity, empty server ticker, NO renderer | 0.648 (+0.316) | 3.2 µs | 0.711 (+0.023) |
| `06-repro-render_only` | mod block entity, empty `block_entity_submit`, no ticker | 0.662 (+0.330) | 3.3 µs | 0.549 |
| `07-repro-both` | empty ticker + empty submit | 0.610 (+0.279) | 2.8 µs | 0.659 |
| `08-repro-furnace` | vanilla furnace (ticker, no renderer) | 0.313 (-0.019) | about 0 | 0.690 (+0.003) |
| `09-repro-chest` | vanilla chest (real renderer) | 0.394 (+0.062) | 0.6 µs | 0.548 |

**Findings:**
- **Client:**
  - A mod block entity costs about 3 µs per frame in `eg_block_entities` whenever it is in view. That holds even when
    it has no render hook at all (`tick_only`), and an empty hook doesn't change it.
  - A vanilla block entity without a renderer (furnace) costs about 0. A vanilla chest with its full renderer costs
    about 0.6 µs.
  - So the cost is per-mod-block-entity work in the engine's entity geometry pass, not the mod's code.
  - Sunny Evolution's 46 idle blocks cost about 5.5 µs each. So about 3 µs of that is this engine cost, and about
    2.5 µs is our own drawing of animated parts.
- **Server:**
  - The empty mod ticker adds +0.023 ms for 100 blocks, about 0.2 µs each, against 0.03 µs for a furnace.
  - The server spans vary by about ±0.15 ms between captures of the same scene, so the tick dispatch cost per block
    is below what these captures resolve.
  - Sunny Evolution's own idle ticks were cut to about 1.6 µs per block. Its idle block entities no longer have a
    ticker (`ticker_when` with a `sleep` state).
