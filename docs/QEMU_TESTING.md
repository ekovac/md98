# Windows 98 SE Headless QEMU Test Environment

This guide documents how to build and operate the automated **Windows 98 Second Edition** QEMU test harness used to verify `md98.exe` under realistic target hardware constraints (`40 MB` RAM, no MMX/SSE/SSE2, `800x600` @ 16-bit color, 16-bit GDI heap).

## How It Works

Each E2E test run in [`infra/win98-mcp/server.py`](../infra/win98-mcp/server.py):

1. Packages `dist/md98.exe` and `fixtures/` into a fresh Joliet ISO (`/tmp/md98_dist.iso`) using `genisoimage`.
2. Creates an ephemeral copy-on-write clone of `infra/qemu/win98se.qcow2` inside `infra/qemu/work/` via `cp --reflink=auto` (deleted automatically on exit, keeping the base image untouched without relying on `/var/tmp`).
3. Boots QEMU directly into the saved `ready_desktop` snapshot (`~2s` restore time).
4. Hot-inserts the freshly built ISO into the empty CD-ROM drive (`D:`) via QMP `blockdev-change-medium` (`device: "cd0"`), avoiding stale Windows 98 FAT VCACHE issues across snapshot restores.
5. Communicates with [`win98_agent.exe`](../infra/win98_agent/src/main.rs) (running inside Win98's `StartUp` folder) over `COM1` (mapped to a host Unix socket) to launch `D:\md98.exe`, check exit codes, read `C:\MD98LOG.TXT`, and inspect saved files.
6. Drives interactive input via QMP `send-key` and captures screenshots via QMP `screendump` (PPM → PNG).

---

## 1. Host Prerequisites

Install the host tooling:

- **QEMU (32-bit x86):** `qemu-system-i386` and `qemu-img`
- **ISO creation:** `genisoimage` (from `cdrkit` / `genisoimage`)
- **Container runtime:** `podman` or `docker` (for [`scripts/build_win98.sh`](../scripts/build_win98.sh))
- **Disassembler:** `objdump` (from `binutils`, used by [`infra/audit_pe.py`](../infra/audit_pe.py) for the `i586` ISA audit)
- **Python 3.11+** with a virtualenv at `.venv/`:

```bash
# Fedora example
sudo dnf install qemu-system-x86 qemu-img genisoimage podman binutils python3

# Debian / Ubuntu example
sudo apt install qemu-system-x86 qemu-utils genisoimage podman binutils python3-venv

# Create the repository Python venv used by audit_pe.py and win98-mcp/server.py
python3 -m venv .venv
.venv/bin/pip install pefile pillow mcp
```

---

## 2. Create and Install the Windows 98 SE Base Image

You will need your own **Windows 98 Second Edition (4.10.2222 A)** installation ISO (and boot floppy image if your ISO is not El Torito bootable). `infra/qemu/*.qcow2` is gitignored.

### 2.1 Allocate the disk image

```bash
mkdir -p infra/qemu
qemu-img create -f qcow2 infra/qemu/win98se.qcow2 1G
```

### 2.2 Run Windows 98 SE Setup

Use the **exact** machine, CPU, memory, VGA, and IDE topology that the harness expects (changing `-cpu`, `-m`, or IDE slot layout later will break `-loadvm ready_desktop`):

```bash
qemu-system-i386 \
  -M pc \
  -cpu pentium2,-mmx,-sse,-sse2 \
  -m 40 \
  -vga cirrus \
  -drive file=infra/qemu/win98se.qcow2,format=qcow2,if=ide,index=0 \
  -drive id=cd0,file=/path/to/win98se.iso,format=raw,if=ide,index=2,media=cdrom,readonly=on \
  -boot d
```

> **Windows 98 SE + QEMU Install Gotchas:**
> - **Why `-cpu pentium2,-mmx,-sse,-sse2`?** Modern QEMU (10.x+) removed the old `pentiumpro` CPU alias; `pentium2,-mmx,-sse,-sse2` enforces the no-MMX/SSE/SSE2 constraint cleanly while remaining compatible with QEMU's VMState snapshots. *(Our static PE auditor [`infra/audit_pe.py`](../infra/audit_pe.py) separately enforces strict `i586` Pentium codegen with zero `cmov*`/`nopl` instructions for real vintage hardware.)*
> - **Boot floppy `JO.SYS` hang:** If booting from a Win98 floppy image that stalls on CD-ROM detection, remove `JO.SYS` from the floppy image (`mdel`) or boot directly from the El Torito CD-ROM.
> - **Setup Phase 2 soft-reboot hang:** When Win98 Setup finishes copying files and attempts a soft reboot, QEMU can occasionally lose IRQs on warm reset. If it hangs on reboot, close QEMU and cold-start with `-boot c` (keeping the Win98 SE ISO attached until Setup finishes).
> - **Disable boot splash & warnings:** Once installed, edit `C:\MSDOS.SYS` (clearing hidden/read-only/system attributes with `attrib -r -s -h C:\MSDOS.SYS`) and add under `[Options]`:
>   ```ini
>   Logo=0
>   BootWarn=0
>   ```
> - **Display & DLL checks inside Win98 SE:**
>   1. Set Display Properties → Settings to **800 × 600** at **High Color (16 bit)** (Cirrus Logic 5446 PCI driver).
>   2. Disable the screensaver and power-management blanking.
>   3. Confirm `C:\WINDOWS\SYSTEM\RICHED20.DLL` exists (stock on Windows 98 SE).

---

## 3. Build & Install `win98_agent.exe` and Save `ready_desktop`

### 3.1 Cross-compile the in-guest COM1 serial agent

```bash
./scripts/build_win98.sh win98_agent win98_agent
```

This produces `dist/win98_agent.exe` and runs `infra/audit_pe.py` on it.

### 3.2 Package `win98_agent.exe` into a temporary ISO

```bash
mkdir -p /tmp/agent_iso
cp dist/win98_agent.exe /tmp/agent_iso/
genisoimage -quiet -J -r -V AGENT -o /tmp/agent.iso /tmp/agent_iso
```

### 3.3 Copy `win98_agent.exe` to Win98's `StartUp` folder

Boot Win98 SE with the agent ISO inserted:

```bash
qemu-system-i386 \
  -M pc \
  -cpu pentium2,-mmx,-sse,-sse2 \
  -m 40 \
  -vga cirrus \
  -drive file=infra/qemu/win98se.qcow2,format=qcow2,if=ide,index=0 \
  -drive id=cd0,file=/tmp/agent.iso,format=raw,if=ide,index=2,media=cdrom,readonly=on \
  -boot c
```

Inside Windows 98 SE:
1. Copy `D:\win98_agent.exe` to:
   `C:\WINDOWS\Start Menu\Programs\StartUp\win98_agent.exe`
2. Clear the `Read-Only` file attribute on the copied file (files copied from CD-ROM inherit `R`).
3. Shut down Windows 98 SE cleanly (`Start → Shut Down`).

### 3.4 Capture the `ready_desktop` VM snapshot

Boot the VM **with an empty CD-ROM drive** and with the exact `-serial` and `-qmp` sockets used by `server.py`:

```bash
rm -f /tmp/md98_win98_serial.sock /tmp/md98_win98_qmp.sock
qemu-system-i386 \
  -M pc \
  -cpu pentium2,-mmx,-sse,-sse2 \
  -m 40 \
  -vga cirrus \
  -drive file=infra/qemu/win98se.qcow2,format=qcow2,if=ide,index=0 \
  -drive id=cd0,if=ide,index=2,media=cdrom,readonly=on \
  -serial unix:/tmp/md98_win98_serial.sock,server,nowait \
  -qmp unix:/tmp/md98_win98_qmp.sock,server,nowait \
  -boot c
```

Wait until Windows 98 reaches the idle desktop (no hourglass, `win98_agent.exe` running silently in the background). From a second terminal on the host, verify COM1 responds to `PING` and save the `ready_desktop` snapshot via QMP:

```bash
.venv/bin/python3 -c '
import sys
from pathlib import Path
sys.path.insert(0, "infra/win98-mcp")
import server as s

ser = s.SerialClient(s.SERIAL_SOCK, timeout=15)
ser.drain(0.5)
ser.send_line("PING")
pong = ser.read_until(("PONG",), timeout=10)
print("Serial:", pong)
assert "PONG" in pong, "win98_agent did not respond on COM1!"

qmp = s.QmpClient(s.QMP_SOCK, timeout=15)
res = qmp.cmd("human-monitor-command", {"command-line": "savevm ready_desktop"})
print("savevm:", res)
assert "error" not in res
qmp.cmd("quit")
qmp.close()
ser.close()
'
```

Verify the snapshot is recorded in the QCOW2 image:

```bash
qemu-img snapshot -l infra/qemu/win98se.qcow2
```

You should see `ready_desktop` listed.

---

## 4. Running E2E Tests

### CLI Harness (`infra/win98-mcp/server.py`)

```bash
# 1. Cross-compile dist/md98.exe + run static PE32 / i586 ISA audit
.venv/bin/python3 infra/win98-mcp/server.py build-audit

# 2. Boot Win98 SE snapshot, open a fixture, dump metrics, and capture a PNG screenshot
.venv/bin/python3 infra/win98-mcp/server.py run-e2e \
  --fixture fixtures/gfm_kitchen_sink.md \
  --extra-args=--dump-metrics \
  --screenshot /tmp/gfm_check.png

# 3. Simulate live typing via QMP send-key
.venv/bin/python3 infra/win98-mcp/server.py run-e2e \
  --fixture fixtures/basic_markdown.md \
  --type "# Hello Win98" \
  --screenshot /tmp/typing_check.png

# 4. Run as an MCP stdio server (exposes win98_build_and_audit, win98_run_e2e, win98_send_keys)
.venv/bin/python3 infra/win98-mcp/server.py mcp
```

### `md98.exe` Test & Diagnostic CLI Flags

| Flag | Purpose |
| :--- | :--- |
| `--test-fixture <path>` | Load a Markdown fixture on startup (e.g., `D:\fixtures\unicode_bmp.md`) |
| `--headless-exit <ms>` | Automatically dump metrics and close cleanly after `<ms>` without triggering the unsaved-changes prompt |
| `--dump-metrics` | Write structured runtime/GDI/memory stats to `C:\MD98LOG.TXT` on close |
| `--stress-edits <N>` | Execute `N` consecutive editor mutations + preview relayouts + repaints to test for GDI leaks (`gdi_delta=0`) |
| `--save-test <path>` | Automatically save the open buffer to `<path>` (e.g., `C:\OUT.MD`) after 300 ms |
| `--dark-mode`, `--fullscreen` | Override theme / fullscreen state for the test session |
| `--wrap-width 72\|80\|100`, `--live-wrap`, `--reflow-on-save` | Override wrap settings for the test session |
| `--editor-font <face>`, `--editor-size <pt>`, `--preview-font <face>`, `--preview-size <pt>` | Override editor/preview fonts for the test session |

### `win98_agent.exe` COM1 Serial Protocol

Line-delimited ASCII over `COM1` (`115200 8N1`):

| Command | Response |
| :--- | :--- |
| `PING` | `PONG` |
| `MEM` | `MEM load=<pct> total_phys=<B> avail_phys=<B> ...` |
| `RUN <cmdline>` | `STARTED pid=<id>`, waits up to 60 s, then `EXITED pid=<id> code=<rc> elapsed_ms=<ms>` (or `TIMEOUT`) + `MEM ...` |
| `LAUNCH <cmdline>` | `STARTED pid=<id>` (non-blocking) |
| `READ <path>` | `BEGIN_FILE` … file contents … `END_FILE` |
| `STAT <path>` | `STAT size=<bytes>` |
| `COPY <src> <dst>` | `OK COPY` (or `ERR COPY gle=<err>`) |

---

## 5. Troubleshooting & Known Gotchas

- **Read-only attribute from CD-ROM `D:`:** Copying a file from `D:` to `C:` via `CopyFileA` preserves `FILE_ATTRIBUTE_READONLY`, so saving back over that copied file will fail. Always write `--save-test` outputs to a fresh path (e.g., `C:\OUT.MD`) or clear `attrib -r`.
- **Do not use QEMU `-snapshot` in restricted sandboxes:** QEMU's `-snapshot` writes its temporary overlay to `/var/tmp`, which fails if `/var/tmp` is read-only. `server.py` avoids this by cloning `win98se.qcow2` into `infra/qemu/work/` with `cp --reflink=auto` and removing the clone in a `finally:` block.
- **QMP CD-ROM swap key name:** Always pass `{"device": "cd0", "filename": ..., "format": "raw"}` to `blockdev-change-medium` (not `"id": "cd0"`).
- **Snapshot compatibility:** Never alter `-M`, `-cpu`, `-m`, `-vga`, or IDE drive indices without re-saving `ready_desktop`.
- **GDI handle leak check:** Inspect `gdi_delta` in `C:\MD98LOG.TXT` (`gdi_live_final - gdi_live_initial`). Any non-zero value indicates a leaked `HFONT`/`HBRUSH`/`HPEN`/`HBITMAP` on Windows 98's 16-bit GDI heap.
