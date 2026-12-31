//! Monitoring, hardware, connections, process and watch help text.

pub(crate) const STATUS: &str = "\
xtop status - print a snapshot or one section

Usage:
  xtop status [section] [--json]

Sections:
  summary    Complete snapshot (default)
  host       Hostname, OS, kernel, desktop, shell and CPU model
  cpu        Aggregate CPU usage/temperature and per-core details
  memory     RAM total, used, available, free and percentage
  swap       Swap total, used, free and percentage
  load       One, five and fifteen minute load averages
  uptime     System uptime
  disks      Mount points, filesystems and space
  disk-io    Per-device read/write totals and rates
  network    Interfaces with current RX/TX rates, IPs and wireless data
  battery    Batteries with charge percentage and state
  gpu        GPUs with usage, temperature and memory
  routes     System routes (IPv4/IPv6)
  dns        Configured DNS servers

Aliases: mem/ram for memory, disk_io/io for disk-io, net for network,
         batteries for battery, gpus for gpu, all for summary.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit

Without a section, xtop status prints the complete snapshot. Use
'xtop status <section> --help' for one section and 'xtop processes --help'
for the process list.";

pub(crate) const HARDWARE: &str = "\
xtop hardware - print the hardware inventory

Usage:
  xtop hardware [--json]

Reads the sinf hardware inventory: BIOS, board, chassis, RAM modules, PCI
and USB devices, batteries, sensors, displays, storage and network devices.
Fields the platform or permissions do not expose are left empty.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit";

pub(crate) const CONNECTIONS: &str = "\
xtop connections - list open TCP/UDP/Unix sockets

Usage:
  xtop connections [--json]

Lists the open sockets reported by sinf (protocol, local/remote endpoint,
state, socket inode and owning uid). TCP byte counters are not included.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit";

pub(crate) const PROCESSES: &str = "\
xtop processes - one-shot process list

Usage:
  xtop processes [options]

Options:
  --json              Print a machine-readable JSON object
  --sort <column>     cpu (default), memory (mem), pid or name
  --asc               Sort ascending
  --desc              Sort descending (default)
  --limit <n>         Maximum rows; 0 means all (default 20)
  --filter <text>     Only process names containing text
  -h, --help          Show this help and exit";

pub(crate) const WATCH: &str = "\
xtop watch - periodic system snapshots

Usage:
  xtop watch [options]

Options:
  --json, --jsonl     Print one compact JSON object per sample
  --interval <ms>     Sampling interval (default 1000, minimum 100)
  --count <n>         Stop after n samples; 0 means run until Ctrl-C
  -h, --help          Show this help and exit";
