//! Bounded per-process CPU history for small braille sparks (UX9.1).
//!
//! Fed once per tick from the visible process list (the same sorted +
//! capped list that rides in the snapshot): every process in that list gets
//! one sample per tick. Storage stays flat:
//!
//! - at most `max_pids` pids are tracked — the kernel's process cap
//!   (`XTOP_MAX_PROCESSES`, default 200 — the same env var and default the
//!   sinf provider reads) plus a margin for churn; when the cap is hit
//!   the *oldest* tracked pid is evicted first (FIFO of first-seen pids);
//! - each pid keeps at most `max_samples` (30) samples; older ones drop off
//!   the front, so the series is oldest → newest;
//! - pids that leave the visible list keep their history until evicted by
//!   the pid cap, so a process that flickers out of the top list keeps its
//!   spark for a while.
//!
//! The `WidgetState::process_cpu_history` implementation hands out owned
//! copies; a pid that was never seen (or was evicted) yields an empty
//! series, and renderers draw nothing for it.

#[cfg(test)]
mod tests;
mod tracker;

pub use tracker::ProcessCpuHistory;
