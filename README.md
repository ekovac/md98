# md98

A **GitHub-Flavored Markdown** editor and live previewer for *Windows 98 SE*, written in Rust (`rust9x`), mostly by a robot.

![md98 editing its own README.md in split view on Windows 98 SE](docs/demo.png)

## Features

- [x] Native `RichEdit 2.0` editor (4 MB limit, lossless UTF-16 `EM_STREAMIN`/`EM_STREAMOUT` streaming) + double-buffered GDI `TextOutW` preview (zero `unicows.dll`)
- [x] GitHub-Flavored Markdown: headings, **bold**, *italic*, ~~strikethrough~~, `inline` & fenced code blocks, blockquotes, nested lists, task lists, two-pass tables, autolinks, and smart punctuation
- [x] Split View, Editor Only, Preview Only, `Ctrl+P` Preview/Editor flip, and `F11` borderless Full Screen mode preserving cursor and scroll position
- [x] Light & Dark themes (`View -> Dark Mode`), customizable Editor & Preview fonts (`ChooseFontA`), plus synced scrolling and draggable splitter
- [x] Markdown Reflow (`Ctrl+R`), Live Auto-Wrap, and Reflow on Save at `72`, `80`, or `100` columns
- [x] Native Win98 Find (`Ctrl+F`), Find Next (`F3`), and Replace (`Ctrl+H`) dialogs
- [x] Persistent preferences stored in `HKCU\Software\md98` and unsaved-changes confirmation prompts

## Target Hardware & Specs

| Spec | Target |
| :--- | :--- |
| **OS** | Windows 98 Second Edition (4.10.2222 A), PE32 Subsystem 4.0 |
| **CPU** | Intel Pentium (`i586`) or newer (no `CMOV`/`NOPL`/MMX/SSE/SSE2) |
| **RAM** | 40 MB total (< 4 MB working set) |
| **Display** | 800x600 @ 16-bit color, cached GDI objects (zero handle leaks) |
| **DLLs** | Stock Win98 SE ANSI (`*A`) DLLs only — zero `unicows.dll` |
| **Binary** | ~280 KB standalone `md98.exe` |

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+N` / `Ctrl+O` / `Ctrl+S` | New / Open / Save |
| `Ctrl+Q` | Exit (prompts if modified) |
| `Ctrl+Z` / `X` / `C` / `V` / `A` | Undo / Cut / Copy / Paste / Select All |
| `Ctrl+F` / `F3` / `Ctrl+H` | Find / Find Next / Replace |
| `Ctrl+R` | Reflow selection or document to configured column width |
| `Ctrl+P` | Toggle between Preview Only and Editor Only |
| `F11` | Toggle Full Screen (low-distraction borderless mode) |

## Preferences & CLI Options

Preferences are saved automatically under `HKEY_CURRENT_USER\Software\md98` (`ViewMode`, `DarkMode`, `SyncScroll`, `WrapWidth`, `LiveWrap`, `ReflowOnSave`, `SplitPos`, `EditorFontFace`, `EditorFontSize`, `PreviewFontFace`, and `PreviewFontSize`).

Command-line flags override stored preferences for the current session:

```text
md98.exe [file.md] [--dark-mode] [--fullscreen] [--wrap-width 72|80|100] [--live-wrap] [--reflow-on-save]
```

## Architecture

- [`crates/md98-core`](crates/md98-core) — Platform-independent GFM parser (`pulldown-cmark`), integer-only arena layout engine behind a `TextMeasurer` trait, CP1252 ↔ UTF-8 transcoder, Markdown reflow/live-wrap engine, and search/replace logic.
- [`crates/md98-win32`](crates/md98-win32) — Minimal Win32 ANSI (`*A`) SDI shell (`KERNEL32`, `USER32`, `GDI32`, `ADVAPI32`, `COMDLG32`, `COMCTL32`, `RICHED20`), cached GDI resources, viewport-sized double buffer, and Registry preference storage.
- [`infra/`](infra) — Podman/Docker `rust9x` cross-compilation container, static PE32/Win98 SE export & `i586` ISA auditor (`audit_pe.py`), and headless QEMU/QMP/COM1 Windows 98 SE verification harness.

## Building & Testing

```bash
# Run platform-independent core unit tests on the host
cargo test -p md98-core

# Cross-compile dist/md98.exe (i586-rust9x-windows-msvc) and run static PE32 + ISA audit
./scripts/build_win98.sh md98-win32 md98

# Run headless Windows 98 SE E2E verification (requires QEMU VM setup)
.venv/bin/python3 infra/win98-mcp/server.py run-e2e \
  --fixture fixtures/gfm_kitchen_sink.md \
  --extra-args=--dump-metrics \
  --screenshot /tmp/gfm_check.png
```

For full setup details, see:
- [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) — Containerized `rust9x` (`i586`) cross-compilation toolchain, `r9xrsrt`, `xwin`, and PE32/ISA auditing.
- [docs/QEMU_TESTING.md](docs/QEMU_TESTING.md) — Headless Windows 98 SE QEMU VM setup, `win98_agent.exe`, and `ready_desktop` snapshot workflow.

## License

Code is licensed under the MIT License — see [LICENSE](LICENSE).

Application icon (`crates/md98-win32/assets/md98.ico`) is adapted from the `accessories-text-editor` icon by the [GNOME Project](https://www.gnome.org) (Adwaita Legacy Icon Theme), licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) / LGPL-3.0 — see [ICON_LICENSE.txt](crates/md98-win32/assets/ICON_LICENSE.txt).
