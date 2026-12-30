use crate::core::state::history::MetricsHistory;

#[test]
fn test_history_new() {
    let h = MetricsHistory::new(100);
    assert!(h.cpu.is_empty());
    assert!(h.mem.is_empty());
    assert!(h.net_rx.is_empty());
    assert!(h.net_tx.is_empty());
}

#[test]
fn test_history_new_has_ux8_series_empty() {
    let h = MetricsHistory::new(100);
    assert!(h.disk_read.is_empty());
    assert!(h.disk_write.is_empty());
    assert!(h.load.is_empty());
}

#[test]
fn test_history_reset_cpu() {
    let mut h = MetricsHistory::new(10);
    h.push_cpu(0, 1.0, 50.0);
    h.push_cpu(1, 2.0, 60.0);
    assert_eq!(h.cpu.len(), 2);
    h.reset_cpu(4);
    assert_eq!(h.cpu.len(), 4);
    assert!(h.cpu[0].is_empty());
}

#[test]
fn test_history_auto_resize_cpu() {
    let mut h = MetricsHistory::new(10);
    h.push_cpu(5, 1.0, 99.0);
    assert_eq!(h.cpu.len(), 6);
    assert_eq!(h.cpu[5][0], (1.0, 99.0));
}
