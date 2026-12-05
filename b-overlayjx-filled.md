> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

## What and why

Fixes #7144. On Windows, the first start after any change to the installed mods spends most of its time in `mods.overlay`. Building a new content root (`Overlay::new`, `crates/sunrise-sim/src/mod_content.rs`) ran `link()`, which on `not(unix)` recursed into every folder of the prepared base and hard-linked each file. On Unix the same `link()` makes one symlink per top-level entry.

Measured on Windows 11 with a 26.3 base of 28,674 files (659 MiB):
- Hard-linking the base the way `link()` did, outside the game: 43.7 s (1.55 ms per link). `remove_dir_all` of the result: 12.7 s.
- Start to title with a 1-item mod, cold: 29.5 s, against 7.7 s with no mod. With a 2,458-entry mod, `mods.overlay` alone took 51.5 s.
- The same mod on a warm start (same content set): `mods.overlay` took 2.6 s. The cost depends on the number of base files, not on the mod's items.

The fix:
- `link()` on Windows links a folder as an NTFS junction to the base's folder. A junction needs no privilege, unlike `symlink_dir`, which needs Developer Mode. A new root then costs a few dozen names, as on Unix.
- If a junction can't be made (the root or the base is on a share, or the filesystem has no reparse points), `link_with` falls back to the old per-file links (hard link, copy fallback) for that folder. It doesn't try a junction again below that folder. Files are linked as before.
- `Overlay::dir()` already made a linked folder real before a write under it. It removed the link with `remove_file`, which can't remove a junction. A directory link (`FileTypeExt::is_symlink_dir`) is now removed with `remove_dir`, which removes the junction and leaves the base's folder alone. `Overlay::write` is unchanged.
- Removing an old root (`remove_dir_all` in `Overlay::new`, `prune_roots`, `StagingRoot`) doesn't follow a junction. std's Windows `remove_dir_all` (`library/std/src/sys/fs/windows/remove_dir_all.rs`) opens every entry with `FILE_OPEN_REPARSE_POINT` (and `OBJ_DONT_REPARSE` where available). A junction is a folder to `fill_dir_buff`, so it is opened as itself. That is an empty folder, which is then deleted. A new test checks this.
- `sunrise-sim` forbids unsafe code, so the FFI (`DeviceIoControl(FSCTL_SET_REPARSE_POINT)` with a mount-point `REPARSE_DATA_BUFFER` whose target is `\??\C:\…`, `GetFileInformationByHandleEx(FileAttributeTagInfo)` for the tests, and `GetDriveTypeW` to skip shares) lives in a new `sunrise_threads::junction` module. That crate already holds the OS calls the forbidding crates can't make. It uses the `windows-sys` 0.61 that `sunrise-threads` already depends on, with three more features (`Win32_Storage_FileSystem`, `Win32_System_Ioctl`, `Win32_System_SystemServices`). `Cargo.lock` is unchanged and no new package is added.

Files:
- `crates/sunrise-threads/src/junction.rs` (new): `make`, `is_junction`.
- `crates/sunrise-threads/src/lib.rs`, `crates/sunrise-threads/Cargo.toml`: the module and the `windows-sys` features.
- `crates/sunrise-sim/src/mod_content.rs`: `link`, `link_with`, `Overlay::dir`.
- `crates/sunrise-sim/src/mod_content_tests.rs`: four new `#[cfg(windows)]` tests:
  - `the_overlay_links_the_base_folders_as_junctions`
  - `writing_under_a_junction_makes_its_folder_real_and_leaves_the_base_alone`
  - `removing_the_root_leaves_every_base_file_in_place`
  - `a_folder_is_linked_file_by_file_where_no_junction_can_be_made` (a forced refusal, plus a UNC target that `make` refuses without leaving a folder)

Unix is unchanged.

## Kind

- [x] fix: no label

## Layer

Mod content loading (the content root's overlay) and the OS-call crate. No new dependency and no mod API change.

## Vanilla reference

None. Vanilla has no content root: this is Sunrise's prepared-resources overlay.

## Self-check

Short check as accepted by the reviewers: changed tests + clippy on the touched crates; the full `pr_ready --quick` block follows as a comment.

Head `c9759c74836365ec384bfa6d312b391461495fa3`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d).

1. New and changed tests: `cargo test --locked --no-fail-fast -p sunrise-sim --lib -- --include-ignored mod_content::tests::the_overlay_links_the_base_folders_as_junctions mod_content::tests::writing_under_a_junction_makes_its_folder_real_and_leaves_the_base_alone mod_content::tests::removing_the_root_leaves_every_base_file_in_place mod_content::tests::a_folder_is_linked_file_by_file_where_no_junction_can_be_made mod_content::tests::the_overlay_shares_the_base_files mod_content::tests::writing_into_the_overlay_leaves_the_base_alone mod_content::tests::a_file_is_linked_or_else_copied` (exit 0):

```
running 7 tests
test mod_content::tests::a_file_is_linked_or_else_copied ... ok
test mod_content::tests::a_folder_is_linked_file_by_file_where_no_junction_can_be_made ... ok
test mod_content::tests::the_overlay_shares_the_base_files ... ok
test mod_content::tests::the_overlay_links_the_base_folders_as_junctions ... ok
test mod_content::tests::writing_under_a_junction_makes_its_folder_real_and_leaves_the_base_alone ... ok
test mod_content::tests::writing_into_the_overlay_leaves_the_base_alone ... ok
test mod_content::tests::removing_the_root_leaves_every_base_file_in_place ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 3725 filtered out; finished in 0.07s
```

2. Touched crates' tests: `cargo test --locked --no-fail-fast  -p sunrise-sim -p sunrise-threads  --lib` (exit 0):

```
test result: ok. 2961 passed; 0 failed; 771 ignored; 0 measured; 0 filtered out; finished in 57.91s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.45s
```

3. `cargo clippy --locked -p sunrise-sim -p sunrise-threads --all-targets -- -D warnings` with Rust 1.99.1, the CI toolchain (exit 0): clean.

Timing: a local, not committed release-mode test on the same Windows 11 machine. It builds an overlay over a prepared 26.3 base of 28,184 files, writes one file under `data/`, then removes the root, two rounds each.

| | main fdcab23ce5 | this PR |
|---|---|---|
| `Overlay::new`, round 1 / 2 | 29.1 s / 16.5 s | 51.7 ms / 25.9 ms |
| first write under `data/` (the folder becomes real), round 1 / 2 | 1.2 ms / 1.0 ms | 652 ms / 205 ms |
| `remove_dir_all` of the root, round 1 / 2 | 6.6 s / 9.5 s | 85.8 ms / 81.8 ms |

In game on an earlier main, the cold `mods.overlay` startup span was 23.6 to 77.9 s across mod sets, and a mod with one item already paid about 21 s.

Run here: `rustfmt --edition 2024` on the changed files, and the Python CI checks (`tests.test_mod_api_boundary`, `tests.test_recursive_wire`, `tests.test_mod_api_struct_kinds`, `check_lists.py`, `check_stand_ins.py`, `check_ignored_test_rows.py`), all passing.

Behaviour change to note: like the Unix symlinks, a junction follows the base, so a root sees a re-prepared base's files instead of keeping the old data, as a hard link did.
