> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

The two new daily tests at the reviewed head, run with `--include-ignored` on Windows. Both pass:

Head `ef9baa6a33a5bab1df926a0204fbdf9713634e50`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d).

`cargo test --locked --no-fail-fast -p sunrise-client --lib -- --include-ignored cut_layout::game::remote::tests::chat_window_and_input_tests::a_mods_tagged_chat_line_replaces_and_removes_on_a_connections_chat cut_layout::game::remote::tests::chat_window_and_input_tests::a_mods_tagged_chat_line_replaces_and_removes_on_the_windows_own_chat` (exit 0):

```
running 2 tests
test cut_layout::game::remote::tests::chat_window_and_input_tests::a_mods_tagged_chat_line_replaces_and_removes_on_the_windows_own_chat ... ok
test cut_layout::game::remote::tests::chat_window_and_input_tests::a_mods_tagged_chat_line_replaces_and_removes_on_a_connections_chat ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 4854 filtered out; finished in 36.69s
```
