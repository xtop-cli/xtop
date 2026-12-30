use crate::core::state::ProcessSortBy;

use super::support::{proc, snapshot_with, test_state};

#[test]
fn test_sort_cycle_covers_columns_and_directions() {
    let mut state = test_state(vec![]);
    // Boot: CPU%, descending (classic high-first order).
    assert_eq!(state.process_sort, ProcessSortBy::Cpu);
    assert!(state.process_sort_desc);

    // Each press alternates: flip the current column's direction, then
    // advance to the next column (which starts descending). The full
    // cycle visits every (column, direction) pair and wraps to the boot
    // state after 4 columns x 2 directions presses.
    let expected: &[(ProcessSortBy, bool)] = &[
        (ProcessSortBy::Cpu, false),    // press 1: toggle desc -> asc
        (ProcessSortBy::Memory, true),  // press 2: next column, desc
        (ProcessSortBy::Memory, false), // press 3: toggle
        (ProcessSortBy::Pid, true),     // press 4: next column, desc
        (ProcessSortBy::Pid, false),    // press 5: toggle
        (ProcessSortBy::Name, true),    // press 6: next column, desc
        (ProcessSortBy::Name, false),   // press 7: toggle
        (ProcessSortBy::Cpu, true),     // press 8: wrap to CPU, desc
    ];
    for &(column, desc) in expected {
        state.cycle_sort();
        assert_eq!(state.process_sort, column);
        assert_eq!(state.process_sort_desc, desc);
    }
}

#[test]
fn test_sorted_processes_honors_direction() {
    let snap = snapshot_with(vec![
        proc(101, "alpha", 10.0, 100),
        proc(102, "bravo", 90.0, 300),
        proc(103, "charlie", 50.0, 200),
    ]);

    // Descending (default): largest CPU% first.
    let state = test_state(vec![]);
    assert!(state.process_sort_desc);
    let view = state.sorted_processes(&snap);
    let pids: Vec<u32> = view.iter().map(|p| p.pid).collect();
    assert_eq!(pids, [102, 103, 101]);

    // Ascending: smallest CPU% first.
    let mut state = test_state(vec![]);
    state.process_sort_desc = false;
    let view = state.sorted_processes(&snap);
    let pids: Vec<u32> = view.iter().map(|p| p.pid).collect();
    assert_eq!(pids, [101, 103, 102]);

    // PID column: descending (high pid first) in its default direction,
    // ascending (low pid first) when toggled.
    let mut state = test_state(vec![]);
    state.process_sort = ProcessSortBy::Pid;
    let view = state.sorted_processes(&snap);
    let pids: Vec<u32> = view.iter().map(|p| p.pid).collect();
    assert_eq!(pids, [103, 102, 101]);
    state.process_sort_desc = false;
    let view = state.sorted_processes(&snap);
    let pids: Vec<u32> = view.iter().map(|p| p.pid).collect();
    assert_eq!(pids, [101, 102, 103]);
}
