//! Process rows and extended per-process data.

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f64,
    pub memory: u64,
    pub user_id: Option<String>,
    pub state: String,
    pub cmd: String,

    /// Full path to the executable on disk
    pub exe_path: Option<String>,
    /// Parent process ID
    pub parent_pid: Option<u32>,
    /// Full command-line argument vector (argv)
    pub cmd_full: Vec<String>,

    /// Process start time as epoch seconds
    pub start_time: u64,
    /// Seconds since process started
    pub run_time: u64,
    /// Effective user ID (may differ from uid on SUID binaries)
    pub effective_user_id: Option<String>,
    /// Group ID
    pub group_id: Option<String>,
    /// Process working directory
    pub cwd: Option<String>,
    /// Number of threads
    pub thread_count: u64,

    /// Number of open file descriptors
    pub open_files: u64,
    /// Max allowed file descriptors
    pub open_files_limit: u64,
    /// Total bytes read from disk by this process
    pub disk_total_read_bytes: u64,
    /// Total bytes written to disk by this process
    pub disk_total_write_bytes: u64,
    /// Environment variables
    pub environ: Vec<String>,
    /// Session ID
    pub session_id: Option<u32>,
}

/// Extended details for one process in the snapshot.
#[derive(Debug, Clone, Default)]
pub struct ProcessDetails {
    pub pid: u32,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub read_syscalls: u64,
    pub write_syscalls: u64,
    pub priority: Option<i32>,
    pub nice: Option<i32>,
    pub affinity: Option<Vec<usize>>,
    pub security_context: Option<String>,
    pub cgroup_memory_total: Option<u64>,
    pub cgroup_memory_rss: Option<u64>,
    pub network_rx_bytes: Option<u64>,
    pub network_tx_bytes: Option<u64>,
    pub thread_kind: Option<String>,
    pub open_files: Vec<String>,
    pub namespaces: Vec<String>,
}
