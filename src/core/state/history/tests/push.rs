use crate::core::state::history::MetricsHistory;

#[test]
fn test_history_push_cpu() {
    let mut h = MetricsHistory::new(3);
    h.push_cpu(0, 1.0, 50.0);
    h.push_cpu(0, 2.0, 60.0);
    assert_eq!(h.cpu[0].len(), 2);
    h.push_cpu(0, 3.0, 70.0);
    h.push_cpu(0, 4.0, 80.0);
    assert_eq!(h.cpu[0].len(), 3);
    assert_eq!(h.cpu[0][0], (2.0, 60.0));
}

#[test]
fn test_history_push_mem() {
    let mut h = MetricsHistory::new(2);
    h.push_mem(1.0, 30.0);
    h.push_mem(2.0, 40.0);
    assert_eq!(h.mem.len(), 2);
    h.push_mem(3.0, 50.0);
    assert_eq!(h.mem.len(), 2);
    assert_eq!(h.mem[0], (2.0, 40.0));
}

#[test]
fn test_history_push_net() {
    let mut h = MetricsHistory::new(5);
    h.push_net(1.0, 100.0, 200.0);
    assert_eq!(h.net_rx.len(), 1);
    assert_eq!(h.net_tx[0], (1.0, 200.0));
}

#[test]
fn test_history_push_disk() {
    let mut h = MetricsHistory::new(2);
    h.push_disk(1.0, 100.0, 50.0);
    h.push_disk(2.0, 120.0, 60.0);
    assert_eq!(h.disk_read.len(), 2);
    assert_eq!(h.disk_write[1], (2.0, 60.0));
    // Bounded like the other histories.
    h.push_disk(3.0, 130.0, 70.0);
    assert_eq!(h.disk_read.len(), 2);
    assert_eq!(h.disk_read[0], (2.0, 120.0));
    assert_eq!(h.disk_write[0], (2.0, 60.0));
}

#[test]
fn test_history_push_load() {
    let mut h = MetricsHistory::new(3);
    h.push_load(1.0, 0.5);
    h.push_load(2.0, 0.8);
    assert_eq!(h.load.len(), 2);
    h.push_load(3.0, 1.1);
    h.push_load(4.0, 1.4);
    assert_eq!(h.load.len(), 3);
    assert_eq!(h.load[0], (2.0, 0.8));
}
