# Windows 98 SE Cross-Compilation Toolchain (`rust9x`)

`md98` cross-compiles standalone **PE32 Windows 98 SE** binaries (`dist/md98.exe`, `dist/win98_agent.exe`) from Linux using a pinned, containerized [`rust9x`](https://github.com/rust9x/rust) toolchain, `rust-lld`, `xwin` import libraries, and the static [`r9xrsrt`](https://github.com/rust9x/r9xrsrt) C runtime.

Everything is automated by [`scripts/build_win98.sh`](../scripts/build_win98.sh) and [`infra/Dockerfile.rust9x`](../infra/Dockerfile.rust9x); this guide explains the host requirements, every component inside the container, the compiler/linker flags, and how the static PE32 & ISA audit gate works.

---

## 1. Host Prerequisites

| Requirement | Purpose |
| :--- | :--- |
| **Podman** (preferred) or **Docker** | Builds and runs the `md98-rust9x:1.100.0-v2` cross-compilation container |
| **Rust** (standard host toolchain, optional) | Runs fast host unit tests (`cargo test -p md98-core`) |
| **Python 3** + `pefile` (`.venv/bin/python3`) | Runs [`infra/audit_pe.py`](../infra/audit_pe.py) on `dist/*.exe` after every build |
| **GNU `binutils` (`objdump`)** or `llvm-objdump` | Disassembles `.text` during the `i586` ISA check in `audit_pe.py` |

```bash
# Host packages (Fedora example)
sudo dnf install podman binutils python3

# Python venv used automatically by infra/audit_pe.py
python3 -m venv .venv
.venv/bin/pip install pefile pillow mcp
```

> **SELinux note:** `scripts/build_win98.sh` automatically appends `:Z` to bind-mount volumes when using `podman`, and leaves volumes unadorned for `docker`.

---

## 2. Building Binaries

```bash
# Build md98.exe (default package & binary) and run the static PE32/ISA audit
./scripts/build_win98.sh

# Equivalent explicit invocation
./scripts/build_win98.sh md98-win32 md98

# Build the in-guest QEMU serial test agent (dist/win98_agent.exe)
./scripts/build_win98.sh win98_agent win98_agent
```

On the first run, `scripts/build_win98.sh` builds the container image `md98-rust9x:1.100.0-v2` (~2–4 minutes, one-time). Subsequent runs reuse the cached container image and `.cargo-cache/` registry volume, compiling and auditing `dist/md98.exe` in ~4 seconds.

### Rebuilding the Container Image

`scripts/build_win98.sh` skips `podman build` whenever `md98-rust9x:1.100.0-v2` already exists locally. If you modify [`infra/Dockerfile.rust9x`](../infra/Dockerfile.rust9x), remove the cached image first:

```bash
podman rmi md98-rust9x:1.100.0-v2   # or: docker rmi md98-rust9x:1.100.0-v2
./scripts/build_win98.sh
```

---

## 3. Inside `infra/Dockerfile.rust9x`

Each layer in [`infra/Dockerfile.rust9x`](../infra/Dockerfile.rust9x) solves a specific Windows 98 SE / Linux cross-compilation constraint:

1. **Base Image (`debian:trixie-slim`)**
   - The precompiled Linux `rust9x-1.100.0-v2` toolchain binary requires `GLIBC 2.39+`, `GLIBCXX 3.4.32+`, and `OpenSSL 3.2+`, which are present in Debian Trixie (older Debian Bookworm / Ubuntu 22.04 bases fail to launch `rustc`).
2. **Pinned `rust9x` Toolchain (`rust9x-1.100.0-v2`)**
   - Downloaded from `rust9x/rust` releases into `/opt/rust9x` and linked via `rustup toolchain link rust9x /opt/rust9x`.
   - Provides Windows 9x target specs (`i586-rust9x-windows-msvc`), `-Z unicows=no`, and `rust-lld`.
3. **x86 Windows SDK Import Libraries (`xwin 0.10.0`)**
   - `xwin --accept-license --arch x86 splat` downloads the 32-bit x86 Windows SDK `.lib` import libraries (`kernel32.lib`, `user32.lib`, `gdi32.lib`, `advapi32.lib`, `comdlg32.lib`, `comctl32.lib`, etc.) into `/opt/winlibs`.
   - Creates both lowercase and UPPERCASE symlinks so `rust-lld` resolves case-sensitive Linux library lookups cleanly.
4. **Sparse `rust-src` for `-Z build-std`**
   - Clones only `/library`, `/Cargo.toml`, `/Cargo.lock`, `/.gitmodules` from the exact `rust9x-1.100.0-v2` tag into `/opt/rust9x/lib/rustlib/src/rust`, plus initializes the `library/backtrace` submodule.
   - Required so `cargo` can rebuild `std` and `panic_abort` with strict `-C target-cpu=pentium -C target-feature=-mmx,-sse,-sse2` and `optimize_for_size`.
5. **Static C Runtime (`r9xrsrt` → `/opt/r9xrsrt/lib/libcmt.lib`)**
   - Stock `msvcrt.dll` on Windows 98 SE is missing many symbols modern Rust/MSVC CRT objects expect, and shipping newer VC++ runtimes breaks the standalone zero-dependency goal.
   - [`r9xrsrt`](https://github.com/rust9x/r9xrsrt) provides a tiny static `libcmt.lib` replacement backed strictly by Win9x `KERNEL32.DLL` APIs.
   - **Critical:** `r9xrsrt` is also compiled with `RUSTFLAGS="-C target-cpu=pentium -C target-feature=-mmx,-sse,-sse2 -C link-args=/NODEFAULTLIB"` so no `cmov*` or `nopl` instructions leak into the final binary via the CRT.

---

## 4. Target, Compiler & Linker Flags (`.cargo/config.toml`)

Configured in [`.cargo/config.toml`](../.cargo/config.toml) and [`Cargo.toml`](../Cargo.toml):

| Setting | Value | Why |
| :--- | :--- | :--- |
| Target triple | `i586-rust9x-windows-msvc` | Unlike `i686-*-windows-msvc` (which refuses `-sse2` for ABI reasons), `i586` cleanly permits disabling MMX/SSE/SSE2. |
| `-C target-cpu=pentium` | Strict `i586` | Guarantees zero `CMOV`/`NOPL`/`FCOMI`/`FCMOV` instructions so `md98.exe` runs on original Pentium, Pentium MMX, AMD K6, and Pentium Pro hardware alike. |
| `-C target-feature=-mmx,-sse,-sse2` | No SIMD | Prevents `0xC000001D` Illegal Instruction faults on pre-MMX/pre-SSE CPUs. |
| `-C target-feature=+crt-static` | Static CRT | Links `/opt/r9xrsrt/lib/libcmt.lib`; zero external `MSVCRT`/`VCRUNTIME` DLLs. |
| `-Z unicows=no` | Native ANSI/GDI | Avoids redistributing Microsoft's proprietary `unicows.dll`; `md98` uses native `*A` Win32 APIs plus stock Win98 UTF-16 `RichEdit` streaming and `GDI32` `TextOutW`. |
| `/SUBSYSTEM:WINDOWS,4.0` & `/OSVERSION:4.0` | PE32 v4.0 | Required for Windows 98 SE's loader to accept the executable (higher subsystem versions like 5.0/6.0 are rejected on Win98). |
| `/STACK:262144` | 256 KB stack | Keeps per-thread committed RAM tiny on 40 MB machines. |
| `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true` | Size-optimized release | Keeps `dist/md98.exe` under ~300 KB (including the embedded `.ico` PE resource). |

### Embedded Application Icon Resource (`build.rs`)

[`crates/md98-win32/build.rs`](../crates/md98-win32/build.rs) compiles [`crates/md98-win32/assets/md98.ico`](../crates/md98-win32/assets/md98.ico) directly into a standard Win32 `.res` file (`RT_ICON` 1–4 + `RT_GROUP_ICON` 1) in pure Rust and passes it to `rust-lld` via `cargo:rustc-link-arg`, requiring no external `rc.exe` or `windres`.

---

## 5. Static PE32 & ISA Audit Gate (`infra/audit_pe.py`)

Every build automatically runs [`infra/audit_pe.py`](../infra/audit_pe.py) against [`infra/win98se_exports.json`](../infra/win98se_exports.json) (an export allowlist extracted directly from stock Windows 98 SE `4.10.2222 A` system DLLs).

It fails the build if ANY of the following are violated:
1. **PE Header:** Must be PE32 (`0x10B`), `i386` (`0x14C`), `SubsystemVersion == 4.0`, `OperatingSystemVersion == 4.0`.
2. **DLL Allowlist:** Only stock Win98 SE DLLs are permitted (`KERNEL32.DLL`, `USER32.DLL`, `GDI32.DLL`, `ADVAPI32.DLL`, `COMDLG32.DLL`, `COMCTL32.DLL`, `RICHED20.DLL`), with zero delay-load imports and zero `unicows.dll`.
3. **Symbol Allowlist:** Every imported function name and ordinal must exist in stock Windows 98 SE's export table for that DLL.
4. **ISA Disassembly Scan (`objdump -d`):** Rejects any post-Pentium (`cmov*`, `fcmov*`, `fcomi*`, `fucomi*`, `nopl`, `nopw`, `sysenter`, `fxsave`), MMX, SSE, SSE2, or `xmm`/`mm` register instructions in `.text`.
5. **Size Budget:** Warns if the binary exceeds `512 KB`.

You can also run the auditor standalone with JSON output:

```bash
.venv/bin/python3 infra/audit_pe.py --json dist/md98.exe
```
