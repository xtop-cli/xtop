use crate::core::state::history::MetricsHistory;

#[test]
fn test_history_set_max_points() {
    let mut h = MetricsHistory::new(10);
    for i in 0..20 {
        h.push_mem(i as f64, i as f64);
        h.push_disk(i as f64, i as f64, i as f64);
        h.push_load(i as f64, i as f64);
    }
    assert_eq!(h.mem.len(), 10);
    assert_eq!(h.disk_read.len(), 10);
    assert_eq!(h.disk_write.len(), 10);
    assert_eq!(h.load.len(), 10);
    h.set_max_points(5);
    assert_eq!(h.mem.len(), 5);
    assert_eq!(h.disk_read.len(), 5);
    assert_eq!(h.disk_write.len(), 5);
    assert_eq!(h.load.len(), 5);
}
