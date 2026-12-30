use super::*;

#[test]
fn history_returns_oldest_to_newest() {
    let mut h = ProcessCpuHistory::new();
    h.push(10, 1.0);
    h.push(10, 2.0);
    h.push(10, 3.0);
    assert_eq!(h.history(10), vec![1.0, 2.0, 3.0]);
}

#[test]
fn per_pid_samples_are_bounded_to_the_window() {
    let mut h = ProcessCpuHistory::new_with_limits(100, 4);
    for i in 0..10 {
        h.push(7, i as f64);
    }
    assert_eq!(h.history(7), vec![6.0, 7.0, 8.0, 9.0]);
}

#[test]
fn pid_cap_evicts_the_oldest_tracked_pid() {
    let mut h = ProcessCpuHistory::new_with_limits(3, 30);
    h.push(1, 1.0);
    h.push(2, 2.0);
    h.push(3, 3.0);
    assert_eq!(h.len(), 3);
    // Fourth distinct pid evicts pid 1 (FIFO of first-seen pids).
    h.push(4, 4.0);
    assert_eq!(h.len(), 3);
    assert!(h.history(1).is_empty(), "oldest pid evicted first");
    assert_eq!(h.history(2), vec![2.0]);
    assert_eq!(h.history(4), vec![4.0]);
}

#[test]
fn existing_pids_do_not_count_against_the_cap() {
    let mut h = ProcessCpuHistory::new_with_limits(2, 30);
    h.push(1, 1.0);
    h.push(2, 2.0);
    // Re-pushing existing pids never evicts.
    h.push(1, 1.5);
    h.push(2, 2.5);
    assert_eq!(h.len(), 2);
    assert_eq!(h.history(1), vec![1.0, 1.5]);
    assert_eq!(h.history(2), vec![2.0, 2.5]);
}

#[test]
fn evicted_pid_reseeds_a_fresh_series() {
    let mut h = ProcessCpuHistory::new_with_limits(1, 30);
    h.push(1, 1.0);
    h.push(2, 2.0); // evicts pid 1
    assert!(h.history(1).is_empty());
    h.push(1, 99.0);
    assert_eq!(h.history(1), vec![99.0]);
}

#[test]
fn unknown_pid_returns_empty() {
    let h = ProcessCpuHistory::new();
    assert!(h.history(424_242).is_empty());
}
