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
