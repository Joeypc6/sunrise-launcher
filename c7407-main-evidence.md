> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

As promised in the Self-check: the two `sunrise-client-render` failures and the clippy stop, run on main `1427a62e9c59ac8f4e593d5339b42f83ea16d967` on the same Windows machine. Both fail there exactly as they do at this PR's head.

`cargo test --locked --no-fail-fast -p sunrise-client-render --lib -- --exact glsl_spirv_dump_tests::glsl_spirv_dump_matches_the_committed_fixture light_storage_tests::light_reads_follow_vanilla_storage`:

```
test light_storage_tests::light_reads_follow_vanilla_storage ... FAILED
test glsl_spirv_dump_tests::glsl_spirv_dump_matches_the_committed_fixture ... FAILED
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 2605 filtered out; finished in 0.12s
```

`cargo clippy --locked -p sunrise-mod-vocab -p sunrise-client-render -p sunrise-client-gameplay -p sunrise-client --all-targets -- -D warnings` with Rust 1.99.1 on main:

```
error: struct `Marker` is never constructed
   --> crates\sunrise-client-gameplay\src\game\modding\native_block_sprites.rs:224:12
error: struct `Source` is never constructed
   --> crates\sunrise-client-gameplay\src\game\modding\native_block_sprites.rs:229:12
error: could not compile `sunrise-client-gameplay` (lib test) due to 2 previous errors
```

That is #7096: main's own unused test fixture, not code this PR touches.
