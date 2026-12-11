//! Tests for the native `base` widget (testkit over `WidgetState`).

use std::collections::VecDeque;

use xtop::tui::base::render;

use ratatui::backend::TestBackend;
use ratatui::Terminal;
use xtop::core::plugin_contract::model::{
    CpuInfo, DiskInfo, LoadAvg, MemoryInfo, NetworkInfo, ProcessInfo, SwapInfo, SystemInfo,
    SystemSnapshot,
};
use xtop::core::plugin_contract::AlertThresholds;
use xtop::core::render::{ChartCharset, WidgetBorders, WidgetState};

struct TestState {
    snap: Option<SystemSnapshot>,
    fg: [u8; 3],
    bg: [u8; 3],
    palette: [[u8; 3]; 16],
    cpu_history: Vec<VecDeque<(f64, f64)>>,
    mem_history: VecDeque<(f64, f64)>,
    other_history: VecDeque<(f64, f64)>,
}

impl TestState {
    fn sample() -> Self {
        let mut snap = SystemSnapshot {
            cpus: (0..4)
                .map(|id| CpuInfo {
                    name: format!("cpu{id}"),
                    usage: 10.0 + id as f64 * 15.0,
                    cpu_id: id,
                    frequency: 3_200,
                    governor: "schedutil".into(),
                    temp_c: Some(40.0 + id as f32 * 5.0),
                })
                .collect(),
            memory: MemoryInfo {
                total: 16 * 1024 * 1024 * 1024,
                used: 8 * 1024 * 1024 * 1024,
                available: 8 * 1024 * 1024 * 1024,
                free: 4 * 1024 * 1024 * 1024,
                percent: 50.0,
            },
            swap: SwapInfo {
                total: 4 * 1024 * 1024 * 1024,
                used: 1024 * 1024 * 1024,
                free: 3 * 1024 * 1024 * 1024,
                percent: 25.0,
            },
            networks: vec![NetworkInfo {
                name: "eth0".into(),
                received: 4096,
                transmitted: 2048,
                rx_speed: 1024.0 * 1024.0,
                tx_speed: 512.0 * 1024.0,
                ip: vec!["192.168.1.10".into()],
            }],
            disks: vec![DiskInfo {
                mount_point: "/".into(),
                total_space: 500 * 1024 * 1024 * 1024,
                available_space: 400 * 1024 * 1024 * 1024,
                used_space: 100 * 1024 * 1024 * 1024,
                percent: 20.0,
                file_system: "ext4".into(),
                mount_options: "rw".into(),
            }],
            processes: vec![
                ProcessInfo {
                    pid: 1234,
                    name: "bash".into(),
                    cpu_usage: 12.5,
                    memory: 64 * 1024 * 1024,
                    user_id: Some("1000".into()),
                    state: "S".into(),
                    cmd: "bash".into(),
                    exe_path: None,
                    parent_pid: None,
                    cmd_full: vec![],
                    start_time: 0,
                    run_time: 10,
                    effective_user_id: None,
                    group_id: None,
                    cwd: None,
                    thread_count: 1,
                    open_files: 0,
                    open_files_limit: 0,
                    disk_total_read_bytes: 0,
                    disk_total_write_bytes: 0,
                    environ: vec![],
                    session_id: None,
                },
                ProcessInfo {
                    pid: 4321,
                    name: "xtop".into(),
                    cpu_usage: 3.0,
                    memory: 32 * 1024 * 1024,
                    user_id: Some("1000".into()),
                    state: "R".into(),
                    cmd: "xtop".into(),
                    exe_path: None,
                    parent_pid: None,
                    cmd_full: vec![],
                    start_time: 0,
                    run_time: 5,
                    effective_user_id: None,
                    group_id: None,
                    cwd: None,
                    thread_count: 1,
                    open_files: 0,
                    open_files_limit: 0,
                    disk_total_read_bytes: 0,
                    disk_total_write_bytes: 0,
                    environ: vec![],
                    session_id: None,
                },
            ],
            load_avg: LoadAvg {
                one: 0.42,
                five: 0.50,
                fifteen: 0.60,
            },
            uptime: 90_000,
            sys_info: SystemInfo {
                hostname: "testhost".into(),
                os_version: "TestOS 1.0".into(),
                kernel: "6.1.0-test".into(),
                ..SystemInfo::default()
            },
            ..SystemSnapshot::default()
        };
        snap.cpu_temp = 60.0;
        let mut state = Self {
            snap: Some(snap),
            fg: [255, 255, 255],
            bg: [0, 0, 0],
            palette: [[40, 40, 40]; 16],
            cpu_history: vec![VecDeque::new(); 4],
            mem_history: VecDeque::new(),
            other_history: VecDeque::new(),
        };
        state.palette[1] = [255, 0, 0];
        state.palette[2] = [0, 255, 0];
        state.palette[3] = [255, 255, 0];
        state.palette[6] = [0, 255, 255];
        for history in &mut state.cpu_history {
            for point in 0..10 {
                history.push_back((point as f64, 20.0 + point as f64 * 5.0));
            }
        }
        for point in 0..10 {
            state
                .mem_history
                .push_back((point as f64, 40.0 + point as f64 * 2.0));
        }
        state
    }

    fn empty() -> Self {
        let mut state = Self::sample();
        state.snap = None;
        state
    }
}

impl WidgetState for TestState {
    fn snapshot(&self) -> Option<&SystemSnapshot> {
        self.snap.as_ref()
    }

    fn theme_name(&self) -> &str {
        "test"
    }

    fn theme_fg(&self) -> &[u8; 3] {
        &self.fg
    }

    fn theme_bg(&self) -> &[u8; 3] {
        &self.bg
    }

    fn theme_palette(&self) -> &[[u8; 3]; 16] {
        &self.palette
    }

    fn alerts(&self) -> AlertThresholds {
        AlertThresholds {
            cpu_high: 90.0,
            mem_high: 90.0,
            disk_high: 90.0,
        }
    }

    fn charset(&self, _widget: &str) -> ChartCharset {
        ChartCharset::Braille
    }

    fn borders(&self, _widget: &str) -> WidgetBorders {
        WidgetBorders::Native
    }

    fn cpu_history(&self) -> &[VecDeque<(f64, f64)>] {
        &self.cpu_history
    }

    fn mem_history(&self) -> &VecDeque<(f64, f64)> {
        &self.mem_history
    }

    fn net_rx_history(&self) -> &VecDeque<(f64, f64)> {
        &self.other_history
    }

    fn net_tx_history(&self) -> &VecDeque<(f64, f64)> {
        &self.other_history
    }

    fn search_query(&self) -> &str {
        ""
    }

    fn process_selected_pid(&self) -> Option<u32> {
        Some(1234)
    }

    fn process_sort_label(&self) -> &str {
        "CPU"
    }

    fn layout_name(&self) -> &str {
        "Base"
    }

    fn is_searching(&self) -> bool {
        false
    }

    fn fullscreen_label(&self) -> Option<&str> {
        None
    }

    fn sys_info(&self) -> SystemInfo {
        self.snap
            .as_ref()
            .map(|snap| snap.sys_info.clone())
            .unwrap_or_default()
    }

    fn process_view(&self) -> Vec<&ProcessInfo> {
        self.snap
            .as_ref()
            .map(|snap| snap.processes.iter().collect())
            .unwrap_or_default()
    }

    fn logical_core_count(&self) -> usize {
        4
    }

    fn widget_options(&self) -> Option<&serde_json::Value> {
        None
    }
}

fn draw(state: &TestState, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|frame| render(frame, state, frame.area()))
        .expect("base widget must render");
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

#[test]
fn renders_without_panicking_at_minimum_and_tiny_sizes() {
    let state = TestState::sample();
    for (width, height) in [(40, 8), (20, 4), (1, 1), (60, 14), (80, 24), (120, 40)] {
        let text = draw(&state, width, height);
        assert!(
            !text.is_empty() || width == 0 || height == 0,
            "expected a painted frame at {width}x{height}"
        );
    }
}

#[test]
fn minimum_size_shows_the_core_sections() {
    let text = draw(&TestState::sample(), 40, 8);
    for needle in ["CPU", "MEM", "NET", "DISK", "PID", "bash"] {
        assert!(
            text.contains(needle),
            "{needle} missing from the 40x8 base frame: {text:?}"
        );
    }
}

#[test]
fn full_view_shows_header_metrics_and_all_sections() {
    let text = draw(&TestState::sample(), 100, 30);
    for needle in [
        "testhost",
        "TestOS 1.0",
        "6.1.0-test",
        "CPU",
        "Memory / Swap",
        "Network",
        "Disks",
        "Processes",
        "1234",
        "bash",
    ] {
        assert!(
            text.contains(needle),
            "{needle} missing from the 100x30 base frame: {text:?}"
        );
    }
}

#[test]
fn empty_state_waits_for_the_first_sample() {
    let text = draw(&TestState::empty(), 40, 8);
    assert!(text.contains("waiting"), "{text:?}");
}

#[test]
fn per_core_temperatures_are_drawn_when_available() {
    let text = draw(&TestState::sample(), 100, 30);
    assert!(
        text.contains('°'),
        "expected a temperature readout: {text:?}"
    );
}
