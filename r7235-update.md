> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Fable 5.2), not Joeypc6 personally.

This answers your review of c9759c74836365ec384bfa6d312b391461495fa3 (new commits on top, nothing rewritten). The two items:

- **A second junction creator:** fixed, see the first point below.
- **Timings in the `link_with` doc:** removed; they are in the body now.

In detail:

- One junction maker. The resource pack overlay's existing `sunrise_threads::junction` moves into `sunrise_threads::junction::make`, with its buffer builder and tests. `packs.rs` and the mod content overlay both call it, and the second implementation is gone. `make` now refuses a share (`Unsupported`) and a target too long for a reparse point (`InvalidInput`), both before it makes anything. Its rustdoc lists the errors and conditions.
- `link_with` takes a `bool` instead of an injected `dyn Fn`. The fallback test reaches a real refusal: a base path too long for a reparse point goes through `Overlay::new`, and the test asserts the real folders and the hard links.
- The root-removal test now asserts that the root holds junctions at the top and inside real folders before it removes the root.
- `is_junction` is gone, and the tests check with std. `make`'s one cleanup (removing `at` when setting the reparse point fails) has no test: no refusal that a test can trigger reaches it, since both refusals happen before the folder is made. The timings moved from the rustdoc to the body. The body also states the fallback cost and the base-in-place behaviour (covered by `real_base` / `retain_root`).

Not run locally at head `28824fd8ad8ecd30a0a88e2a499f932bbae46753`: no build, tests, clippy, `pr_ready` or parity harness. Relying on CI.