# Benchmarks — xtop vs resource monitors (X Linux, x86_64)

*X Linux (rolling) · Intel Core i7-14650HX (24 threads) · 93.89 GiB · 2026-12-30. Times in ms, RSS in MiB; medians unless noted. TUI: 7 runs, 2 warm-ups, PTY 120x40, isolated bwrap sandbox. CLI: 5 runs, 1 warm-up, isolated HOME/XDG/TMPDIR. Shared host (load average ~13 at end); compare ratios/medians rather than absolute values across machines.*

## TUI monitors — startup and steady state

| Tool | Version | Stack | First content ms (med / mean / p95) | Steady CPU % (med / mean) | Steady RSS MiB (med / mean / p95) |
| --- | --- | --- | ---: | ---: | ---: |
| **xtop** | 0.1.3 | Rust | 61.9 / 65.1 / 88.0 | 1.98 / 1.70 | 8.6 / 8.5 / 8.6 |
| **btop** | 1.4.8-1 | C++ | 17.9 / 17.5 / 18.2 | 0.00 / 0.21 | 32.8 / 32.8 / 32.9 |
| **htop** | 3.5.3-1 | C | 44.9 / 44.3 / 47.7 | 0.50 / 0.64 | 7.7 / 7.7 / 7.8 |
| **bottom** | 0.16.1-1 | Rust (btm) | 25.8 / 23.1 / 27.0 | 1.00 / 1.21 | 15.0 / 15.0 / 15.1 |
| **glances** | 5.0.1-1 | Python 3 | 137.5 / 143.7 / 180.0 | 3.50 / 3.57 | 51.5 / 51.3 / 51.6 |
| **bpytop** | 1.0.68-2 | Python 3 | 216.2 / 219.1 / 234.5 | 1.49 / 1.35 | 49.1 / 49.0 / 49.2 |
| **bashtop** | 0.9.25-2 | Bash/awk | 93.2 / 94.3 / 104.8 | 9.95 / 9.75 | 32.4 / 32.4 / 32.4 |
| **top** | 4.0.8-1 | C (procps-ng) | 215.9 / 217.0 / 221.8 | 0.00 / 0.07 | 5.7 / 5.7 / 5.7 |

First content = first ≥4 visible non-space characters after ANSI stripping (terminal color/cursor queries answered). CPU includes main process plus current descendants and reaped child CPU (`cutime`/`cstime`); 2 s settle + 2 s sample window; 1 tick = 0.5 % of one core over that window, so 0.00 for btop/top is refresh-cadence/quantization, not zero work. RSS sums live process-tree `VmRSS` at the two samples.

## CLI startup (`--version`)

| Tool | Command | Wall ms | CPU ms | RSS MiB |
| --- | --- | ---: | ---: | ---: |
| xtop | `xtop --version` | 0.9 | 0.8 | 3.5 |
| btop | `btop --version` | 1.7 | 1.5 | 5.3 |
| htop | `htop --version` | 0.8 | 0.7 | 2.7 |
| bottom | `btm --version` | 1.1 | 0.9 | 4.6 |
| glances | `glances --version` | 91.1 | 90.3 | 31.3 |
| bpytop | `bpytop --version` | 92.8 | 92.2 | 40.0 |

## One-shot snapshots and CLI workloads

| Tool | Workload | Command | Wall ms | CPU ms | RSS MiB | Output |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| xtop | xtop --version | `--version` | 0.9 | 0.8 | 3.3 | 11 B |
| xtop | xtop status --json | `status --json` | 265.1 | 57.1 | 7.6 | 15.2 KiB |
| xtop | xtop status memory --json | `status memory --json` | 1.3 | 1.1 | 4.8 | 0.8 KiB |
| xtop | xtop status cpu --json | `status cpu --json` | 234.9 | 4.5 | 5.0 | 4.6 KiB |
| xtop | xtop status disks --json | `status disks --json` | 6.9 | 2.0 | 5.2 | 5.1 KiB |
| xtop | xtop status network --json | `status network --json` | 234.4 | 3.4 | 5.2 | 1.3 KiB |
| xtop | xtop hardware --json | `hardware --json` | 21.3 | 7.2 | 4.8 | 31.0 KiB |
| xtop | xtop connections --json | `connections --json` | 11.2 | 9.0 | 5.8 | 162.7 KiB |
| xtop | xtop processes --json | `processes --json` | 263.2 | 52.4 | 7.4 | 38.4 KiB |
| xtop | xtop info --json | `info --json` | 1.0 | 0.9 | 4.2 | 0.6 KiB |
| top | top -b -n 1 -w 200 | `-b -n 1 -w 200` | 215.6 | 15.2 | 5.4 | 55.2 KiB |
| glances | glances --stdout-json cpu,mem,load --stop-after 1 | `--stdout-json cpu,mem,load --stop-after 1` | 2155.7 | 281.4 | 44.8 | 0.6 KiB |
| free | free -b | `-b` | 1.1 | 0.9 | 2.6 | 0.2 KiB |
| uptime | uptime | `(no args)` | 1.1 | 0.9 | 3.0 | 0.1 KiB |
| ps | ps -eo pid,comm,%cpu,%mem | `-eo pid,comm,%cpu,%mem` | 12.3 | 12.0 | 3.6 | 21.6 KiB |
| ps | ps -eo pid= (count) | `-eo pid=` | 8.3 | 8.1 | 3.6 | 5.1 KiB |

`xtop status` (summary), `status cpu`, `status network`, and `processes` include the 200 ms CPU sampling warm-up. Quick paths (`memory`, `disks`, `hardware`, `connections`, `info`, `--version`) avoid it. `glances --stop-after 1` still performs a full Python startup and one refresh cycle (~2.16 s).

## Footprint

| Tool | Version | Stack | Source | Package (compressed) | Installed footprint | Executable | Notes |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| **xtop** | 0.1.3 | Rust | local release binary | — | 6.05 MiB | 6.05 MiB | Cargo.lock: 214 packages, 204 unique crate names |
| btop | 1.4.8-1 | C++ | Arch extra | 611.4 KiB | 1.71 MiB | 1.56 MiB | GPU_SUPPORT=true (build output) |
| htop | 3.5.3-1 | C | Arch extra | 180.0 KiB | 0.41 MiB | 395.2 KiB | ncursesw; libcap/libnl system |
| bottom | 0.16.1-1 | Rust (btm) | Arch extra | 2.65 MiB | 6.73 MiB | 5.33 MiB | binary name `btm` |
| glances | 5.0.1-1 | Python 3 | Arch extra | 1.31 MiB | 7.15 MiB + 22.0 MiB Python deps | 205 B | Python 3; 16 Python deps in /tmp (4.44 MiB compressed / 22.0 MiB installed) |
| bpytop | 1.0.68-2 | Python 3 | Arch extra | 58.7 KiB | 0.26 MiB + 1.14 MiB psutil | 210.8 KiB | Python 3; + python-psutil 1.14 MiB installed (212.8 KiB compressed) |
| bashtop | 0.9.25-2 | Bash/awk | Arch extra | 47.5 KiB | 0.20 MiB | 201.6 KiB | Bash/awk; shell tools from system |
| top | 4.0.8-1 | C | system procps-ng | — | — | 139.8 KiB | system binary; package files not extracted |

## Tool inventory

| Tool | Version | Stack | TUI | Non-interactive / export | Config | Source |
| --- | --- | --- | --- | --- | --- | --- |
| **xtop** | 0.1.3 | Rust | yes | `status`, `processes`, `hardware`, `connections`, `info` (`--json`) | JSON/JSONC | local release build |
| btop | 1.4.8-1 | C++ | yes | none | `btop.conf` | Arch extra |
| htop | 3.5.3-1 | C | yes | none (TUI only) | `htoprc` | Arch extra |
| bottom | 0.16.1-1 | Rust | yes | none (TUI only) | TOML | Arch extra |
| glances | 5.0.1-1 | Python 3 | yes | `--stdout-json`, `--stdout`, `--stop-after` | config file | Arch extra + Python deps |
| bpytop | 1.0.68-2 | Python 3 | yes | none | JSON config | Arch extra + psutil |
| bashtop | 0.9.25-2 | Bash/awk | yes | none | config file | Arch extra |
| top | 4.0.8-1 | C (procps-ng) | yes | `-b -n 1 -w 200` | `toprc` | system |

## Takeaways

| Observation | Result |
| --- | --- |
| Fastest TUI first content | btop 17.9 ms; bottom 25.8 ms; htop 44.9 ms; xtop 61.9 ms; bashtop 93.2 ms; glances 137.5 ms; bpytop 216.2 ms; top 215.9 ms |
| Lowest steady RSS | top 5.71 MiB; htop 7.70 MiB; **xtop 8.57 MiB**; bottom 14.96 MiB; bashtop 32.38 MiB; btop 32.82 MiB; bpytop 49.07 MiB; glances 51.52 MiB |
| Lowest steady CPU (median) | btop/top 0.00 % (refresh quantization), htop 0.50 %, bottom 1.00 %, bpytop 1.49 %, **xtop 1.98 %**; bashtop 9.95 % |
| Fastest xtop snapshot | `info --json` 1.0 ms; `status memory --json` 1.3 ms; `status disks --json` 6.9 ms; `connections --json` 11.2 ms; `hardware --json` 21.3 ms |
| Full xtop snapshot | `status --json` 265.1 ms, 57.1 ms CPU, 7.6 MiB (includes 200 ms CPU warm-up); `processes --json` 263.2 ms, 52.4 ms CPU |
| Comparable full snapshots | top `-b -n 1 -w 200` 215.6 ms / 15.2 ms CPU; glances `--stdout-json` 2155.7 ms / 281.4 ms CPU |
| Single-binary footprint | xtop 6.05 MiB; btop 1.56 MiB; htop 395.2 KiB; bottom 5.33 MiB; bashtop 0.20 MiB script |
| Extra runtime footprint | glances 7.15 MiB + 22.0 MiB Python deps; bpytop 0.26 MiB + 1.14 MiB psutil |

## Methodology and limitations

- **Host:** X Linux (rolling), kernel 7.3.4-arch1-1-x, Intel Core i7-14650HX (24 logical CPUs), 93.89 GiB RAM; 2026-12-30. Shared host under desktop/QEMU load (load average ~13; earlier samples reached ~25); treat absolute numbers as noisy and compare medians/ratios. Terminal size 120x40, `TERM=xterm-256color`, `COLORTERM=truecolor`, `LC_ALL=C.UTF-8`.
- **No system installation:** Arch `extra` packages were downloaded from `geo.mirror.pkgbuild.com` into `/tmp/opencode/xtop-bench/pkgs` and extracted into `/tmp/opencode/xtop-bench/rootfs`. Python 3.14 system interpreter was used with dependencies under `/tmp`; `PYTHONWARNINGS=ignore` suppresses a bpytop DeprecationWarning. btop package build has `GPU_SUPPORT=true`. `xtop` is the local 0.1.3 release binary (`/tmp/opencode/xtop-bench/bin/xtop`), not an installed system package.
- **TUI sandbox:** each run executes inside `bwrap 0.13.1` with user/uts/ipc/cgroup namespaces, read-only `/usr`, `/etc`, `/sys`, `/tools` (`/bench`), a fresh `/proc` mount and `/dev`, private `/tmp`, `/run`, `/var`, and a per-run `/work` holding `HOME`/XDG dirs; network namespace is shared so network panels see real interfaces. Each tool gets 2 warm-ups (config created) and 7 measured runs; config persists across runs for that tool.
- **TUI metrics:** first content is when the PTY first yields ≥4 visible non-space characters after stripping ANSI sequences; the harness answers OSC 10/11 color queries and cursor/DA queries (needed by bottom). Steady-state starts 2 s after first content and samples over the next 2 s; CPU counts process-tree user+sys ticks plus reaped-child `cutime`/`cstime`; RSS averages two process-tree `VmRSS` readings. A single tick is 0.5 % of a core over the 2 s window, so btop/top medians at 0.00 % reflect refresh cadence and tick granularity. `bashtop`/`glances`/`bpytop` numbers include their shell/Python/helper children.
- **CLI metrics:** direct execution (not inside bwrap) with isolated `HOME`, XDG dirs and `TMPDIR`; wall/CPU/RSS from a tiny C `fork+exec+wait4` runner (`runner.c`, `ru_maxrss`; includes the runner's ~1–2 MiB baseline). 1 warm-up + 5 runs; output size is stdout bytes redirected to a file. `free`, `uptime`, `ps` and `top` are system procps-ng 4.0.8-1 binaries.
- **Limitations:** tools expose different panels, refresh intervals, visuals and features; first content is not a complete frame; snapshot formats are not identical; `bashtop` does not support non-interactive `--version`/`--help`; these are single-host measurements, not a controlled statistical study.

*xtop-only timings can be rechecked with `scripts/bench.sh`; the multi-tool TUI/CLI harness and raw JSON (`harness.py`, `cli_bench.py`, `runner.c`, `results-tui.json`, `results-cli.json`) were temporary under `/tmp/opencode/xtop-bench/` for this run and are not committed. Nothing was installed on the system.*

---

## macOS — Apple M4 (aarch64)

*MacBook Air (Apple M4, 10 cores) · 16 GiB · macOS 27.3 (Darwin 27.3.0) · 2026-12-30. Times in ms, RSS in MiB; medians unless noted. TUI: 7 runs, 2 warm-ups, PTY 120x40, isolated HOME/XDG/TMPDIR under /tmp. CLI: 5 runs, 1 warm-up, isolated HOME/XDG/TMPDIR. Shared host (load average ~2.0 at end); compare ratios/medians rather than absolute values across machines and operating systems.*

### TUI monitors — startup and steady state (macOS)

| Tool | Version | Stack | First content ms (med / mean / p95) | Steady CPU % (med / mean) | Steady RSS MiB (med / mean / p95) |
| --- | --- | --- | ---: | ---: | ---: |
| **xtop** | 0.1.3 | Rust | 130.4 / 129.8 / 137.0 | 2.65 / 2.55 | 16.12 / 16.01 / 16.34 |
| **btop** | 1.4.7 | C++ | 15.5 / 15.9 / 17.4 | 1.13 / 1.12 | 13.61 / 13.57 / 13.73 |
| **htop** | 3.5.3 | C | 27.2 / 28.1 / 32.1 | 0.30 / 0.29 | 8.60 / 8.62 / 8.72 |
| **bottom** | 0.16.1 | Rust (btm) | 28.7 / 29.4 / 31.5 | 14.57 / 14.49 | 17.41 / 17.33 / 17.86 |
| **glances** | 5.0.1 | Python 3 | 126.6 / 126.9 / 131.5 | 4.17 / 3.98 | 56.78 / 56.88 / 57.29 |
| **bpytop** | 1.0.68 | Python 3 | 152.2 / 151.7 / 177.5 | 2.63 / 2.87 | 39.13 / 38.39 / 39.98 |
| **bashtop** | 0.9.25 | Bash/awk | 101.2 / 101.1 / 108.5 | 6.51 / 6.58 | 35.59 / 35.51 / 35.70 |
| **top** | macOS BSD top | C | 316.9 / 318.2 / 328.1 | 4.84 / 4.97 | 8.73 / 8.76 / 9.01 |

First content = first ≥4 visible non-space characters after ANSI stripping (terminal color/cursor queries answered). Steady CPU = process-tree user+sys from libproc `proc_pid_rusage` (mach absolute time converted with `mach_timebase_info`, includes descendants), with `ps` cumulative time fallback for platform binaries (`top`); 2 s settle + 2 s sample window. RSS = process-tree resident size averaged over the two samples. Unlike the Linux procps ticks, these counters are continuous (no 0.5 % quantization). macOS `top` is the BSD top from `/usr/bin/top`; btop is Homebrew 1.4.7 (the Linux table used 1.4.8); bottom is the 0.16.1 GitHub release binary; htop is the 3.5.3 Homebrew bottle; glances/bpytop run in isolated venvs (Python 3.15.3, psutil 7.2.2 / 5.9.8); bashtop runs with Homebrew bash 5.3.20 plus GNU coreutils 9.13, gnu-sed 4.10 and gawk 5.4.2 (bottles extracted under /tmp).

### CLI startup (`--version`, macOS)

| Tool | Command | Wall ms | CPU ms | RSS MiB |
| --- | --- | ---: | ---: | ---: |
| xtop | `xtop --version` | 5.2 | 3.5 | 5.1 |
| btop | `btop --version` | 4.6 | 3.1 | 6.6 |
| htop | `htop --version` | 4.3 | 2.9 | 4.9 |
| bottom | `btm --version` | 4.0 | 2.6 | 5.8 |
| glances | `glances --version` | 80.2 | 77.4 | 35.6 |
| bpytop | `bpytop --version` | 53.0 | 50.4 | 27.6 |

The C `fork+exec+wait4` runner plus macOS process launch has a ~1.5–3 ms floor here (`uptime` measures 3.0 ms wall / 1.5 MiB), so these startup figures are ~3–4 ms above their Linux counterparts; compare relative values.

### One-shot snapshots and CLI workloads (macOS)

| Tool | Workload | Command | Wall ms | CPU ms | RSS MiB | Output |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| xtop | xtop --version | `--version` | 4.0 | 2.6 | 5.1 | 11 B |
| xtop | xtop status --json | `status --json` | 267.8 | 62.4 | 14.2 | 10.3 KiB |
| xtop | xtop status memory --json | `status memory --json` | 4.6 | 3.0 | 5.8 | 0.4 KiB |
| xtop | xtop status cpu --json | `status cpu --json` | 246.8 | 8.1 | 6.0 | 1.9 KiB |
| xtop | xtop status disks --json | `status disks --json` | 29.5 | 13.5 | 9.5 | 1.2 KiB |
| xtop | xtop status network --json | `status network --json` | 249.4 | 11.0 | 6.3 | 5.4 KiB |
| xtop | xtop hardware --json | `hardware --json` | 62.0 | 10.1 | 7.5 | 12.2 KiB |
| xtop | xtop connections --json | `connections --json` | 5.6 | 3.7 | 5.5 | 3 B |
| xtop | xtop processes --json | `processes --json` | 268.4 | 60.7 | 14.1 | 19.2 KiB |
| xtop | xtop info --json | `info --json` | 4.6 | 3.0 | 5.5 | 0.7 KiB |
| top | top -l 1 -n 0 | `-l 1 -n 0` | 303.4 | 302.0 | 4.8 | 0.5 KiB |
| glances | glances --stdout-json cpu,mem,load --stop-after 1 | `--stdout-json cpu,mem,load --stop-after 1` | 2177.0 | 231.8 | 53.4 | 0.4 KiB |
| uptime | uptime | `(no args)` | 3.0 | 1.5 | 1.5 | 63 B |
| ps | ps -eo pid,comm,%cpu,%mem | `-eo pid,comm,%cpu,%mem` | 19.6 | 18.8 | 3.0 | 25.4 KiB |
| ps | ps -eo pid= (count) | `-eo pid=` | 9.6 | 8.9 | 2.3 | 4.5 KiB |

`xtop status` (summary), `status cpu`, `status network`, and `processes` include the 200 ms CPU sampling warm-up; quick paths (`memory`, `disks`, `hardware`, `connections`, `info`, `--version`) avoid it. macOS has no `free`, and BSD `top` has no batch `-b` mode (hence `-l 1 -n 0`). `connections --json` returned an empty list (`[]`, 3 B) unprivileged on this host, vs 162.7 KiB on the Linux run.

### Footprint (macOS)

| Tool | Version | Stack | Source | Package (compressed) | Installed footprint | Executable | Notes |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| **xtop** | 0.1.3 | Rust | local release binary | — | 4.64 MiB | 4.64 MiB | Cargo.lock: 214 packages, 204 unique crate names |
| btop | 1.4.7 | C++ | Homebrew (installed) | 0.52 MiB | 1.52 MiB | 1.19 MiB | bottle compressed size from formula 1.4.8; cellar 1.4.7 |
| htop | 3.5.3 | C | Homebrew bottle | 0.15 MiB | 0.41 MiB | 254.2 KiB | extracted bottle, ad-hoc signed, ncurses from Homebrew |
| bottom | 0.16.1 | Rust (btm) | GitHub release tarball | 1.81 MiB | 4.23 MiB | 4.23 MiB | single binary `btm` |
| glances | 5.0.1 | Python 3 | pip wheel + deps | 2.17 MiB | 4.71 MiB + 6.26 MiB Python deps | 198 B | Python 3.15 venv; deps: psutil 7.2.2, requests, urllib3, certifi, idna, charset-normalizer, jinja2, markupsafe, shtab |
| bpytop | 1.0.68 | Python 3 | pip wheel + psutil | 0.32 MiB | 0.21 MiB + 2.09 MiB psutil (+ 0.03 MiB themes) | 210.8 KiB | `bpytop.py` 215,814 B; psutil 5.9.8; Python 3.15 venv |
| bashtop | 0.9.25 | Bash/awk | GitHub tarball | 0.42 MiB | 0.20 MiB | 201.6 KiB | needs Homebrew bash 5.3.20 (3.28 MiB bottle) + GNU coreutils 9.13, gnu-sed 4.10, gawk 5.4.2 on macOS |
| top | macOS BSD top | C | system | — | — | 362.9 KiB | `/usr/bin/top`; not procps-ng |

### Takeaways (macOS)

| Observation | Result |
| --- | --- |
| Fastest TUI first content | btop 15.5 ms; htop 27.2 ms; bottom 28.7 ms; bashtop 101.2 ms; glances 126.6 ms; xtop 130.4 ms; bpytop 152.2 ms; top 316.9 ms |
| Lowest steady RSS | htop 8.60 MiB; top 8.73 MiB; btop 13.61 MiB; xtop 16.12 MiB; bottom 17.41 MiB; bashtop 35.59 MiB; bpytop 39.13 MiB; glances 56.78 MiB |
| Lowest steady CPU (median) | htop 0.30 %; btop 1.13 %; bpytop 2.63 %; **xtop 2.65 %**; glances 4.17 %; top 4.84 %; bashtop 6.51 %; bottom 14.57 % |
| Fastest xtop snapshot | `info --json` 4.6 ms; `status memory --json` 4.6 ms; `connections --json` 5.6 ms; `status disks --json` 29.5 ms; `hardware --json` 62.0 ms |
| Full xtop snapshot | `status --json` 267.8 ms, 62.4 ms CPU, 14.2 MiB (includes 200 ms CPU warm-up); `processes --json` 268.4 ms, 60.7 ms CPU |
| Comparable full snapshots | top `-l 1 -n 0` 303.4 ms / 302.0 ms CPU; glances `--stdout-json` 2177.0 ms / 231.8 ms CPU |
| Single-binary footprint | xtop 4.64 MiB; btop 1.19 MiB (1.52 MiB installed); htop 254.2 KiB (0.41 MiB installed); bottom 4.23 MiB; bashtop 201.6 KiB script (+ bash 5 / GNU tools) |
| Extra runtime footprint | glances 4.71 MiB + 6.26 MiB Python deps; bpytop 0.21 MiB + 2.09 MiB psutil |

### Methodology and limitations (macOS)

- **Host:** MacBook Air (Apple M4, 10 logical CPUs), 17.18 GB (16 GiB) RAM, macOS 27.3 (Darwin 27.3.0), arm64; 2026-12-30. Shared desktop host (load average ~2.0 at end); treat absolute numbers as host-specific and compare medians/ratios. PTY 120x40, `TERM=xterm-256color`, `COLORTERM=truecolor`, `LC_ALL=en_US.UTF-8`.
- **No system installation:** bottom 0.16.1 from the official `bottom_aarch64-apple-darwin.tar.gz`; htop 3.5.3 from the Homebrew `arm64_golden_gate` bottle extracted under `/tmp`, relinked against Homebrew ncurses and ad-hoc signed; btop 1.4.7 was already installed via Homebrew (compressed size measured from the 1.4.8 formula bottle); glances 5.0.1 and bpytop 1.0.68 in separate `/tmp` venvs (Python 3.15.3, pip wheels); bashtop 0.9.25 source tarball run with Homebrew bash 5.3.20 + GNU coreutils 9.13 + gnu-sed 4.10 + gawk 5.4.2 bottles extracted under `/tmp` (bashtop requires `g`-prefixed GNU tools on macOS); `top` is the macOS BSD `/usr/bin/top`. `xtop` is the local 0.1.3 release binary built with Rust 1.97.0.
- **TUI isolation:** no `bwrap` on macOS; each tool runs with isolated `HOME`, XDG dirs and `TMPDIR` under `/tmp`, config persisting across runs for that tool. The PTY harness uses the same query responder as the Linux run (OSC 10/11 colors, DA1/DA2, cursor position, window size, kitty keyboard). 2 warm-ups + 7 measured runs.
- **TUI metrics:** first content is when the PTY first yields ≥4 visible non-space characters after stripping ANSI; steady-state starts 2 s after first content and samples over the next 2 s. CPU is process-tree user+sys from libproc `proc_pid_rusage` (`RUSAGE_INFO_V2`, mach absolute time converted with `mach_timebase_info`, includes descendants) with `ps` cumulative-time fallback where libproc is denied (platform binaries such as `top`); RSS is process-tree `ri_resident_size` (ps RSS fallback) averaged over two samples.
- **CLI metrics:** direct execution with isolated `HOME`/XDG dirs/`TMPDIR`; wall/CPU/RSS from the same C `fork+exec+wait4` runner compiled with clang; `ru_maxrss` is in bytes on macOS. 1 warm-up + 5 runs; output size is stdout bytes. The runner and macOS process launch add a ~1.5–3 ms wall floor.
- **Limitations:** no `free` on macOS; BSD `top` flags differ (`-l 1 -n 0`); tool versions and privileges differ from the Linux run (btop 1.4.7 vs 1.4.8; `connections --json` empty unprivileged); these are single-host measurements, not a controlled statistical study.

*Raw data and harness for this run were temporary under `/tmp/opencode/xtop-bench/` (`tui_bench.py`, `cli_bench.py`, `runner.c`, `results-tui-macos.json`, `results-cli-macos.json`) and are not committed.*

---

## Windows — Intel Core i7-14650HX (x86_64)

*QEMU virtual machine · Windows 11 Pro (26300) · Intel Core i7-14650HX (16 logical CPUs) · 31.4 GiB · 2026-12-31. Times in ms, RSS in MiB; medians unless noted. TUI: 7 runs, 2 warm-ups, ConPTY 120x40, isolated APPDATA/LOCALAPPDATA/TEMP. CLI: 5 runs, 1 warm-up, isolated APPDATA/LOCALAPPDATA/TEMP/TMP. Shared host; compare ratios/medians rather than absolute values across machines and operating systems.*

### TUI monitors — startup and steady state (Windows)

| Tool | Version | Stack | First content ms (med / mean / p95) | Steady CPU % (med / mean) | Steady RSS MiB (med / mean / p95) |
| --- | --- | --- | ---: | ---: | ---: |
| **xtop** | 0.1.3 | Rust | 237.5 / 238.3 / 254.2 | 1.56 / 1.67 | 25.15 / 25.13 / 25.21 |
| **btop4win** | 1.0.5 | C++ | 89.4 / 93.5 / 109.4 | 0.78 / 0.89 | 19.95 / 19.94 / 20.02 |
| **bottom** | 0.16.1 | Rust (btm) | 54.5 / 56.2 / 63.9 | 3.13 / 3.01 | 25.74 / 25.76 / 25.90 |
| **htop-win** | 0.3.1 | Rust | 66.5 / 63.8 / 70.6 | 3.91 / 3.46 | 12.27 / 12.26 / 12.29 |

First content = first ≥4 visible non-space characters after ANSI stripping; the harness answers OSC 10/11 color, DA1/DA2, cursor-position and kitty-keyboard queries. Steady CPU = process-tree kernel+user time from `GetProcessTimes` (includes descendants), quantized to the 15.6 ms Windows tick (0.78 % of one core over the 2 s window), with 2 s settle + 2 s sample window. RSS = process-tree `WorkingSetSize` from `K32GetProcessMemoryInfo`, averaged over the two samples. xtop samples its first full snapshot before drawing (the other monitors paint an initial frame immediately), so its first content is ~0.24 s and includes CPU initialization; on Windows per-core CPU usage comes from `NtQuerySystemInformation` and the sinf GPU list (whose PDH query costs ~0.65 s once per process) loads on a background thread, so the TUI does not wait for PDH; its steady CPU is ~1.6 %. btop4win ships `btop.conf` with `update_ms = 1500`; bottom is the winget MSI build (1 s refresh); htop-win is a native Rust htop clone (1.5 s refresh).

### CLI startup (`--version`, Windows)

| Tool | Command | Wall ms | CPU ms | RSS MiB |
| --- | --- | ---: | ---: | ---: |
| xtop | `xtop --version` | 37.1 | 46.9 | 9.71 |
| btop4win | `btop4win --version` | 30.0 | 31.2 | 8.17 |
| bottom | `btm --version` | 38.3 | 31.2 | 9.76 |
| htop-win | `htop --version` | 29.2 | 15.6 | 7.95 |

The Python spawn runner plus Windows process creation has a ~29 ms floor here (`htop-win --version` measures 29.2 ms), so these startup figures are ~29–37 ms above their Linux counterparts; compare relative values. CPU can exceed wall time when startup uses more than one core.

### One-shot snapshots and CLI workloads (Windows)

| Tool | Workload | Command | Wall ms | CPU ms | RSS MiB | Output |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| xtop | xtop --version | `--version` | 42.8 | 78.1 | 9.71 | 11 B |
| xtop | xtop status --json | `status --json` | 760.3 | 750.0 | 23.18 | 9.9 KiB |
| xtop | xtop status memory --json | `status memory --json` | 45.0 | 78.1 | 9.99 | 0.4 KiB |
| xtop | xtop status cpu --json | `status cpu --json` | 315.8 | 78.1 | 14.53 | 3.1 KiB |
| xtop | xtop status disks --json | `status disks --json` | 45.0 | 46.9 | 10.36 | 2.2 KiB |
| xtop | xtop status network --json | `status network --json` | 270.9 | 46.9 | 10.27 | 0.4 KiB |
| xtop | xtop hardware --json | `hardware --json` | 99.8 | 125.0 | 15.40 | 12.3 KiB |
| xtop | xtop connections --json | `connections --json` | 44.5 | 46.9 | 10.14 | 9.6 KiB |
| xtop | xtop processes --json | `processes --json` | 316.9 | 375.0 | 17.69 | 23.0 KiB |
| xtop | xtop info --json | `info --json` | 39.5 | 46.9 | 9.94 | 0.8 KiB |
| tasklist | tasklist /FO CSV /NH | `/FO CSV /NH` | 442.5 | 281.2 | 12.24 | 7.7 KiB |
| powershell | powershell Get-CimInstance Win32_OperatingSystem (memory) | `-NoProfile -Command` CIM query | 775.9 | 937.5 | 78.26 | 67 B |

`xtop status --json` (summary) includes the 230 ms CPU sampling warm-up, sinf provider setup and a wait for the deferred Windows GPU list (sinf's GPU query initializes PDH, ~0.65 s once per process), landing at ~0.76 s wall; `status cpu` (~0.32 s) samples per-core times natively on Windows (`NtQuerySystemInformation`) and waits the 230 ms warm-up; `processes --json` (~0.32 s) uses the same native sampler and does not wait for GPUs; `status network` (~270 ms) keeps the warm-up and interface refresh; quick paths (`memory`, `disks`, `hardware`, `connections`, `info`, `--version`) avoid both. `status gpu` still calls sinf's GPU list directly (~0.65 s). Windows has no `free`/`uptime`/procps `ps`: `tasklist /FO CSV /NH` and the PowerShell 5.1 `Get-CimInstance Win32_OperatingSystem` memory query are system stand-ins.

### Footprint (Windows)

| Tool | Version | Stack | Source | Package (compressed) | Installed footprint | Executable | Notes |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| **xtop** | 0.1.3 | Rust | local release binary | — | 4.42 MiB | 4.42 MiB | Cargo.lock: 214 packages, 204 unique crate names |
| btop4win | 1.0.5 | C++ | winget (`aristocratos.btop4win`) | 0.99 MiB | 2.69 MiB | 2.59 MiB | binary name `btop4win`; ships `btop.conf` (`update_ms = 1500`), 26 themes, docs |
| bottom | 0.16.1 | Rust (btm) | winget MSI (`Clement.bottom`) | 1.97 MiB | 5.64 MiB | 5.61 MiB | binary name `btm`; MSI + shell completions |
| htop-win | 0.3.1 | Rust | winget (`faratech.htop-win`) | 1.12 MiB | 1.12 MiB | 1.12 MiB | single `htop.exe`; native Rust htop clone |

### Tool inventory (Windows)

| Tool | Version | Stack | TUI | Non-interactive / export | Config | Source |
| --- | --- | --- | --- | --- | --- | --- |
| **xtop** | 0.1.3 | Rust | yes | `status`, `processes`, `hardware`, `connections`, `info` (`--json`) | JSON/JSONC | local release build |
| btop4win | 1.0.5 | C++ | yes | none | `btop.conf` | winget |
| bottom | 0.16.1 | Rust | yes | none (TUI only) | TOML | winget (MSI) |
| htop-win | 0.3.1 | Rust | yes | `--benchmark` timing stats only | `config.json` | winget |

### Takeaways (Windows)

| Observation | Result |
| --- | --- |
| Fastest TUI first content | bottom 54.5 ms; htop-win 66.5 ms; btop4win 89.4 ms; xtop 237.5 ms |
| Lowest steady RSS | htop-win 12.27 MiB; btop4win 19.95 MiB; xtop 25.15 MiB; bottom 25.74 MiB |
| Lowest steady CPU (median) | btop4win 0.78 %; xtop 1.56 % (mean 1.67 %); bottom 3.13 %; htop-win 3.91 % |
| Fastest xtop snapshot | `info --json` 39.5 ms; `connections --json` 44.5 ms; `status memory --json` 45.0 ms; `status disks --json` 45.0 ms; `hardware --json` 99.8 ms |
| Full xtop snapshot | `status --json` 760.3 ms, 750.0 ms CPU, 23.18 MiB (waits for the sinf GPU list); `processes --json` 316.9 ms, 375.0 ms CPU |
| Comparable snapshots | tasklist `/FO CSV /NH` 442.5 ms / 281.2 ms CPU / 12.24 MiB; PowerShell CIM memory query 775.9 ms / 937.5 ms CPU / 78.26 MiB |
| Single-binary footprint | htop-win 1.12 MiB; btop4win 2.59 MiB (2.69 MiB installed); xtop 4.42 MiB; bottom 5.61 MiB (5.64 MiB installed) |

### Methodology and limitations (Windows)

- **Host:** Windows 11 Pro (build 26300), Intel Core i7-14650HX (16 logical CPUs), 31.4 GiB RAM, QEMU virtual machine (`QEMU HARDDISK`, Microsoft Basic Render Driver); 2026-12-31. Shared host; treat absolute numbers as host-specific and compare medians/ratios. PTY 120x40, `TERM=xterm-256color`, `COLORTERM=truecolor`.
- **Installation:** btop4win 1.0.5 (`aristocratos.btop4win`), bottom 0.16.1 (`Clement.bottom`) and htop-win 0.3.1 (`faratech.htop-win`) installed with winget (exact ids); `glances`/`bpytop`/`bashtop`/`htop` have no native Windows package here and were not measured. `xtop` is the local 0.1.3 release binary built with Rust 1.100.0.
- **TUI isolation:** ConPTY via pywinpty 3.1.2. Each tool runs with isolated `APPDATA`/`LOCALAPPDATA`/`TEMP`/`TMP` under temp; `btop4win` reads the `btop.conf` shipped next to its executable and `bottom` resolves `%APPDATA%` through the Windows known-folder API, so their config persists per tool across runs. 2 warm-ups + 7 measured runs.
- **TUI metrics:** first content is when the ConPTY stream first yields ≥4 visible non-space characters after ANSI stripping; steady-state starts 2 s after first content and samples over the next 2 s. CPU is process-tree kernel+user time from `GetProcessTimes` (live descendants only; no exited-child accounting), quantized to the 15.6 ms Windows tick (0.78 % of one core over the 2 s window). RSS is process-tree `WorkingSetSize` from `K32GetProcessMemoryInfo` averaged over two samples.
- **CLI metrics:** direct execution with isolated `APPDATA`/`LOCALAPPDATA`/`TEMP`/`TMP`; wall/CPU/RSS from a Python spawn runner reading `GetProcessTimes` and `K32GetProcessMemoryInfo` (`PeakWorkingSetSize`, includes the runner's ~8–10 MiB baseline); 1 warm-up + 5 runs; output size is stdout bytes. `tasklist` and Windows PowerShell 5.1 are system binaries.
- **Limitations:** Windows has no procps `top`/`free`/`uptime`, so `tasklist /FO CSV /NH` and a PowerShell `Get-CimInstance Win32_OperatingSystem` memory query stand in for process and memory snapshots. On Windows, process details skip the open-file list (sinf's Windows probe walks the whole system handle table per process) and read thread counts from `Process::thread_count()`; sinf exposes no Windows load average or GPU temperature, so those values render as `n/a`/`null` (GPU utilization is `n/a` when DXGI reports no counter), process state stays empty and a zero start time reports age 0. On Windows xtop refreshes CPU details every 5 s, components every 30 s, caches routes/DNS for 15 s and skips the unix-only top-task refresh, because those sinf calls cost milliseconds each there (WMI thermal zone, power-scheme/frequency queries, DNS lookup). CPU usage is sampled natively with `NtQuerySystemInformation(SystemProcessorPerformanceInformation)` (sinf's PDH CPU counters cost ~0.65 s once per process); the sinf GPU list still uses PDH and loads on a background thread after startup (one-shot snapshots that include GPUs wait for it, `processes` and the TUI do not), so `status --json` stays at ~0.76 s while the TUI first frame is ~0.24 s. Refresh intervals differ (btop4win 1500 ms, bottom 1 s, htop-win 1500 ms, xtop 1000 ms), so steady CPU is not normalized; these are single-host measurements, not a controlled statistical study.

*Raw data and harness for this run were temporary under `%TEMP%\opencode\` (`tui_bench_win.py`, `cli_bench_win.py`, `winproc.py`, `results-tui-win.json`, `results-cli-win.json`) and are not committed.*
