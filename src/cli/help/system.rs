//! Monitoring, diagnostics and shell-integration help text.

pub(crate) const MCP: &str = "\
xtop mcp - run the MCP server over stdio

Usage:
  xtop mcp

Starts the MCP extension so AI agents can call the samurai plugin tools.
Requires the opt-in plugin-samurai and mcp-extension addon features (not in
the base build).

Options:
  -h, --help    Show this help and exit";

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

pub(crate) const INFO: &str = "\
xtop info - show build, path and tool information

Usage:
  xtop info [--json]

Prints the version, target, enabled features, configuration/asset/addon
paths, local asset-file counts and whether curl, git and cargo are
available.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit";

pub(crate) const DOCTOR: &str = "\
xtop doctor - diagnose the local installation

Usage:
  xtop doctor [--json]

Checks config-directory writability, config.json and assets.json parsing,
base theme/layout presence, the catalog URL and the external tools used by
downloads and developer commands. Exits with status 1 only when a check
fails; warnings do not fail.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit";

pub(crate) const COMPLETIONS: &str = "\
xtop completions - print shell completions

Usage:
  xtop completions <bash|zsh|fish|powershell|pwsh>

Writes the completion script to stdout.

Options:
  -h, --help    Show this help and exit";

pub(crate) const UPDATE: &str = "\
xtop update - update the running installation

Usage:
  xtop update [options]

Detects the installation medium and uses the same one:
  xpm     installed by the X package manager
  pacman  installed by pacman
  cargo   installed under the cargo bin directory or via cargo install
  binary  standalone release binary; uses the official prebuilt installer

Options:
  --check              Print the installed/latest versions and the command
  --dry-run            Detect the medium and print the command without running
  --method <method>    Force auto, xpm, pacman, cargo, binary (bin)
  --yes, -y            Non-interactive package-manager confirmation and sudo -n
  --force              Reinstall or force a cargo update
  --all-features       Use --all-features for a cargo installation
  --version <version>  Target a release version (cargo and binary)
  --json               Print a machine-readable result
  -h, --help           Show this help and exit";
