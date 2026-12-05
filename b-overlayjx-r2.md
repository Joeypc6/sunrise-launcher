> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Fable 5.2), not by Joeypc6 personally.

## What and why

Fixes #7144. On Windows, the first start after any change to the installed mods spends most of its time in `mods.overlay`. Building a new content root (`Overlay::new`, `crates/sunrise-sim/src/mod_content.rs`) ran `link()`, which on `not(unix)` recursed into every folder of the prepared base and hard-linked each file. On Unix the same `link()` makes one symlink per top-level entry.

Measured on Windows 11 with a 26.3 base of 28,674 files (659 MiB):
- Hard-linking the base the way `link()` did, outside the game: 43.7 s (1.55 ms per link). `remove_dir_all` of the result: 12.7 s.
- Start to title with a 1-item mod, cold: 29.5 s, against 7.7 s with no mod. With a 2,458-entry mod, `mods.overlay` alone took 51.5 s.
- The same mod on a warm start (same content set): `mods.overlay` took 2.6 s. The cost depends on the number of base files, not on the mod's items.

The fix:
- `link()` on Windows links a folder as an NTFS junction to the base's folder. A junction needs no privilege, unlike `symlink_dir`, which needs Developer Mode. A new root then costs a few dozen names, as on Unix.
- One junction maker for the crate: the resource pack overlay's `sunrise_threads::junction` (`crates/sunrise-threads/src/lib.rs` on main, used by `packs.rs` since #1688) moves into `crates/sunrise-threads/src/junction.rs` as `junction::make`, with its REPARSE_DATA_BUFFER builder (`mount_point_buffer`) and its tests. `packs.rs` and the mod content overlay both call it. No second implementation is added. It gains two refusals, both before anything is made:
  - a target, or a parent of `at`, that isn't on a local drive (UNC path, share, network drive: `GetDriveTypeW` is `DRIVE_REMOTE`) gives `ErrorKind::Unsupported`. A junction is followed on the machine that holds it, so one on or to a share can't work. Before, `packs.rs` would have made one that couldn't be followed. Now it mirrors that folder, as it does wherever a junction fails.
  - a target too long for a reparse point (16 KiB, `MAXIMUM_REPARSE_DATA_BUFFER_SIZE`) gives `ErrorKind::InvalidInput`. Before, the builder checked only the 16-bit length fields, and the kernel refused the rest after the folder was made.
  - A failure after `at` is made (a filesystem without reparse points) still removes `at` again, as before.
  - The target's path is now encoded with `encode_wide` rather than `to_string_lossy`, and `\\?\C:\…` is turned into `C:\…` only for a disk path.
- If a junction can't be made, `link_with(target, at, junction: bool)` falls back to the old per-file links (hard link, copy fallback) for that folder. Below that folder it passes `false`, so it doesn't try a junction again. Files are linked as before.
  - Cost of the fallback: each top-level folder (and each child of a folder that a write makes real) first tries a junction. That costs one `std::path::absolute` and one `GetDriveTypeW` for the target and one each for `at`'s parent (not measured; a handful of system calls), against ~1.5 ms per file the fallback then spends hard-linking.
- `Overlay::dir()` already made a linked folder real before a write under it. It removed the link with `remove_file`, which can't remove a junction. A directory link (`FileTypeExt::is_symlink_dir`) is now removed with `remove_dir`, which removes the junction and leaves the base's folder alone. `Overlay::write` is unchanged.
- Removing an old root (`remove_dir_all` in `Overlay::new`, `prune_roots`, `StagingRoot`) doesn't follow a junction. std's Windows `remove_dir_all` opens entries without following reparse points. That is the CVE-2022-21658 fix, shipped in Rust 1.58.1. The test below also pins it: it asserts that the root holds junctions at the top and inside real folders before removing it, then checks that every base file is still there.
- `sunrise-sim` forbids unsafe code, so the FFI stays in `sunrise-threads`, the crate that already holds the OS calls the forbidding crates can't make. It uses the `windows-sys` 0.61 that `sunrise-threads` already depends on, with one more feature (`Win32_Storage_FileSystem`, for `GetDriveTypeW`, the `FILE_FLAG_*` flags and `MAXIMUM_REPARSE_DATA_BUFFER_SIZE`). `Cargo.lock` is unchanged and no new package is added. There's no new public API beyond the move: the tests check junctions with std (`is_symlink_dir` + `read_link`).

Files:
- `crates/sunrise-threads/src/junction.rs` (new): `make` and the moved buffer builder, with its tests.
- `crates/sunrise-threads/src/lib.rs`: the module. `pub fn junction`, `mount_point_buffer` and `junction_tests` move out.
- `crates/sunrise-threads/Cargo.toml`: the `windows-sys` feature.
- `crates/sunrise-client-render/src/packs.rs`: calls `sunrise_threads::junction::make` (one line and its doc).
- `crates/sunrise-sim/src/mod_content.rs`: `link`, `link_with`, `Overlay::dir`.
- `crates/sunrise-sim/src/mod_content_tests.rs`: four new `#[cfg(windows)]` tests:
  - `the_overlay_links_the_base_folders_as_junctions`
  - `writing_under_a_junction_makes_its_folder_real_and_leaves_the_base_alone`: its writes fail if `Overlay::dir` removes a junction with `remove_file`.
  - `removing_the_root_leaves_every_base_file_in_place`: asserts junctions at the top and `data/minecraft/tags/block` as a junction inside real folders, then removes the root.
  - `a_folder_is_linked_file_by_file_where_no_junction_can_be_made`: a real refusal. A base whose verbatim path is about 8,400 units is too long for a reparse point. `make` returns `InvalidInput` and leaves nothing, then `Overlay::new` builds real folders of hard links.
- `junction.rs` tests: the two moved buffer tests, plus `a_name_past_the_reparse_point_limit_is_invalid_input` and `a_junction_to_a_share_is_unsupported_and_leaves_nothing`.

Unix is unchanged.

Behaviour change to note: like the Unix symlinks, a junction follows the base, so a root now depends on the base folder staying in place. Re-preparing the base while a game holds a root changes what that root sees, and deleting the base leaves its junctions dangling, where hard links kept the old data. This is the case Unix roots already have: the root key is built from `real_base` (the canonicalized base), so a re-prepared base at another path gets a new root, and `retain_root` keeps the roots in use from being pruned.

No overlapping open PR. A read-only search of open PRs for `junction`, `7144` and `mod_content` finds only this one for the first two. For `mod_content` it finds #7252 (`perf(mod-content)`: skips the vanilla table rebuild, touching `mod_content/load_conditions.rs` and `mod_content_jar_tests.rs`, not `link`/`Overlay`), plus #7222, #5451, #5766, #7297 and #6971, which are mod API work and don't touch the overlay.

## Kind

- [x] fix: no label

## Layer

Mod content loading (the content root's overlay), the resource pack overlay's junction call, and the OS-call crate. No new dependency and no mod API change.

## Vanilla reference

None. Vanilla has no content root: this is Sunrise's prepared-resources overlay.

## Self-check

Head `28824fd8ad8ecd30a0a88e2a499f932bbae46753`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d78f9c1b33305c0b75e11c3decd588).

Not run locally at head `28824fd8ad8ecd30a0a88e2a499f932bbae46753`: no build, tests, clippy, `pr_ready` or parity harness. Relying on CI.
1. New and changed tests, the content-root dailies, the junction tests and the resource pack tests that call `junction::make`: `cargo test --locked --no-fail-fast -p sunrise-sim -p sunrise-threads -p sunrise-client-render --lib -- --include-ignored mod_content::tests:: junction::tests:: packs:: client_resources::tests::a_resource_pack_overrides_a_texture`.
2. `cargo clippy --locked -p sunrise-sim -p sunrise-threads -p sunrise-client-render --lib --tests -- -D warnings`.
3. `python3 tools/pr_ready.py --quick` on a clean checkout of the head, and the base comparison on fdcab23ce54a3fadb5ce4c3b8e4b20229b1e86f0 for any red row.

Tried in game: no. The startup path is covered by the content-root dailies and the timing test.

Timing: a local, not committed release-mode test on the same Windows 11 machine. It builds an overlay over a prepared 26.3 base of 28,184 files, writes one file under `data/`, then removes the root, two rounds each. It ran on c9759c74836365ec384bfa6d312b391461495fa3, before the move to the existing maker. The timed path is the same: one `make` per top-level folder, then the same `DeviceIoControl` call.

| | main fdcab23ce54a3fadb5ce4c3b8e4b20229b1e86f0 | this PR |
|---|---|---|
| `Overlay::new`, round 1 / 2 | 29.1 s / 16.5 s | 51.7 ms / 25.9 ms |
| first write under `data/` (the folder becomes real), round 1 / 2 | 1.2 ms / 1.0 ms | 652 ms / 205 ms |
| `remove_dir_all` of the root, round 1 / 2 | 6.6 s / 9.5 s | 85.8 ms / 81.8 ms |

In game on an earlier main, the cold `mods.overlay` startup span was 23.6 to 77.9 s across mod sets, and a mod with one item already paid about 21 s.

Run here, at the head: `rustfmt --edition 2024` on the changed files, and the Python CI checks: `tests.test_mod_api_boundary`, `tests.test_recursive_wire` and `tests.test_mod_api_struct_kinds` (35 tests, OK), `check_lists.py` and `check_stand_ins.py` (exit 0), and `check_ignored_test_rows.py` (no problem in the touched crates; no daily added or renamed).
