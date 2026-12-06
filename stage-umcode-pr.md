Umcode only ships Linux builds today. Building the Windows NSIS installer (`pnpm run dist:desktop:win:x64`) from `main` fails at three points; this fixes them.

## Changes

1. **`fork/brand/apply.mjs`: 256px image in the Windows `.ico`.** electron-builder's Windows packager rejects the icon with "Icon must be at least 256x256" because the largest image in `winIco` is 192px. The rebrand now renders a temporary 256px PNG and adds it to the `.ico`.
2. **`scripts/build-desktop-artifact.ts`: Windows payload file limit raised from 80 to 160.** A stock x64 build now packs about 106 files (about 40 server compile-cache files plus the transcribe-cpp Vulkan DLLs), so the payload check fails on an unchanged tree.
3. **`fork/brand/apply.mjs`: find ImageMagick safely on Windows.** `commandExists` probed with `which`, which doesn't exist outside Git Bash; it now uses `where` on Windows. Also, if `magick` wasn't found, the script fell back to `convert`, which on Windows resolves to `System32\convert.exe` (the FAT-to-NTFS disk converter), not ImageMagick. Windows now accepts only `magick`.

## Testing

- `node --test fork/brand/*.test.mjs`: 3/3 pass, before and after.
- Built on Windows 11 x64 from these changes (on `108d70b8`): installer `Umcode-0.1.13-x64.exe` and `win-unpacked` produced, payload check passed (106 files, 25 native modules). Installed and running as the daily app, with the existing `~/.t3/userdata` threads intact.

## Not changed (notes for Windows builders)

- The prerequisite check wants Visual Studio's Spectre-mitigated libraries for node-pty; the build passed with the resource monitor built separately by cargo and `T3CODE_DESKTOP_REUSE_RESOURCE_MONITOR=true`.
- The build is unsigned, and no update repository is set for Windows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
