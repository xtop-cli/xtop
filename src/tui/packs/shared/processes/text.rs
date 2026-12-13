//! Process command/user text and state buckets.

use crate::core::plugin_contract::model::ProcessInfo;
use crate::core::render::WidgetState;

/// The full command line of a process: the argument vector when the kernel
/// populated it, the single `cmd` otherwise, the executable path as the
/// last honest fallback, `?` when nothing is known.
pub fn command_text(p: &ProcessInfo) -> String {
    if !p.cmd_full.is_empty() {
        p.cmd_full.join(" ")
    } else if !p.cmd.is_empty() {
        p.cmd.clone()
    } else if let Some(exe) = &p.exe_path {
        exe.clone()
    } else {
        "?".to_string()
    }
}

/// The user cell: the resolved login name when the kernel has a mapping for
/// the numeric uid, the numeric uid otherwise (never fabricated); rows
/// without a uid string keep the `?` placeholder.
pub fn user_text(state: &dyn WidgetState, p: &ProcessInfo) -> String {
    match p.user_id.as_deref() {
        Some(uid) => match uid.parse::<u32>() {
            Ok(numeric) => state
                .uid_to_name(numeric)
                .unwrap_or_else(|| uid.to_string()),
            Err(_) => uid.to_string(),
        },
        None => "?".to_string(),
    }
}

/// Canonical per-state counts over the snapshot's processes. Buckets: Run,
/// Sleep, Zombie, Idle, Stop by case-insensitive substring on
/// `ProcessInfo.state` (Linux `Run`/`Sleep`/`Zombie`/…); unrecognized
/// non-empty states fold into "Other". An all-empty state list yields no
/// buckets (plain total only) — nothing is fabricated.
pub fn state_buckets(processes: &[ProcessInfo]) -> Vec<(&'static str, usize)> {
    let mut counts: [usize; 6] = [0; 6];
    let mut usable = false;
    for p in processes {
        let state = p.state.trim().to_ascii_lowercase();
        if state.is_empty() {
            continue;
        }
        usable = true;
        let bucket = if state.contains("run") {
            0
        } else if state.contains("sleep") || state.contains("slp") {
            1
        } else if state.contains("zomb") {
            2
        } else if state.contains("idle") {
            3
        } else if state.contains("stop") || state.contains("trac") {
            4
        } else {
            5
        };
        counts[bucket] += 1;
    }
    if !usable {
        return Vec::new();
    }
    const LABELS: [&str; 6] = ["Run", "Sleep", "Zombie", "Idle", "Stop", "Other"];
    LABELS.iter().zip(counts).map(|(&l, n)| (l, n)).collect()
}
