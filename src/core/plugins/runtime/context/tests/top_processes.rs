use crate::core::plugins::runtime::capability::PluginCapability;

use super::fake_host::FakeHost;
use super::samples::{ctx, process};

#[test]
fn top_processes_sorts_by_cpu_desc_before_taking_n() {
    // Deliberately unsorted input: the contract must sort, not the host.
    let processes = vec![
        process(1, 10.0),
        process(2, 90.0),
        process(3, 55.5),
        process(4, 90.0),
        process(5, 1.0),
    ];
    let mut host = FakeHost::new(processes);
    let context = ctx(&mut host, vec![PluginCapability::ReadSystemInfo]);

    let top = context.top_processes(3).unwrap();
    let pids: Vec<u32> = top.iter().map(|p| p.pid).collect();
    // 90.0 twice keeps input order (stable sort): pid 2 before pid 4.
    assert_eq!(pids, vec![2, 4, 3]);
    assert!(top.windows(2).all(|w| w[0].cpu_usage >= w[1].cpu_usage));
}

#[test]
fn top_processes_takes_at_most_n() {
    let processes = (1..=5).map(|i| process(i, f64::from(i))).collect();
    let mut host = FakeHost::new(processes);
    let context = ctx(&mut host, vec![PluginCapability::ReadSystemInfo]);

    assert_eq!(context.top_processes(2).unwrap().len(), 2);
    // More requested than available: everything is returned.
    assert_eq!(context.top_processes(99).unwrap().len(), 5);
}
