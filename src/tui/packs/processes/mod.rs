//! Processes widget: fixed-column process table with a scroll window around
//! the kernel selection (UX7.3 + UX9.4).
//!
//! The rows come ready-filtered and ready-sorted from the contract
//! (`WidgetState::process_view` — the full sorted list, selection anchored
//! by PID), so the highlighted row always matches the kernel's selection.
//! The widget derives the selected index from the PID's position in that
//! list and renders a **viewport window** around it: the selection is always
//! visible, the window starts at row 0 while the selection is near the top,
//! and page jumps keep roughly half a screen of context. All processes in
//! the list are reachable with the existing up/down keys — no kernel change.
//!
//! Columns (right/left aligned, dim `│` separators): PID right (7), Name
//! left (remainder up to the area, truncated with `…`), the **cpu spark**
//! (2–4 glyphs, braille by default; see below), CPU% right (6), Mem right
//! (10), User left (8) and Command left (22). Columns drop from the right
//! when the area is narrow: Command, then User, then Mem, then the
//! total-basis CPU column, then the spark; below the name minimum only
//! `PID | CPU%` remains. Numeric columns are right-aligned; the header row
//! is accent; the sort marker (▼/▲) renders only in the sorted column
//! header cell; zebra rows are on by default.
//!
//! UX9.4 row depth:
//!
//! - **User names** — the User column renders the resolved login name via
//!   `state.uid_to_name(uid)` (the kernel resolves from `/etc/passwd` on
//!   unix, Directory Services on macOS and local accounts on Windows); when
//!   the kernel has no mapping the numeric uid is shown, exactly as before.
//! - **Command** — each row shows the full command line (`cmd_full`,
//!   joined; falling back to `cmd`, then `exe_path`, then `?`) next to the
//!   short program `name`.
//! - **Cpu spark** — a small per-row braille spark of the process's recent
//!   CPU samples (`state.process_cpu_history(pid)`, oldest → newest),
//!   colored by usage through the heat ramp (good below 50% of the axis,
//!   warn to the cpu alert threshold, alert past it): at a glance idle vs
//!   hammering. Braille charset paints braille glyphs (`⣀⣰⣶⣿`), the
//!   block charsets the 8-level block ramp; an empty history draws a dim
//!   `·` placeholder — the spark never fabricates samples.
//!
//! The `options` object (see `docs/widgets.md` "processes") refines:
//!
//! ```json
//! { "cpu": "both", "columns": { "memory": true, "user": true, "cmd": true }, "zebra": true, "tree": false }
//! ```
//!
//! - `cpu`: `"core"` (default) | `"total"` | `"both"` — the display basis of
//!   the per-process `cpu_usage` (which never changes).
//! - `columns.memory` / `columns.user` / `columns.cmd`: show the
//!   Mem/User/Command columns (default true; dropping happens automatically
//!   when the area is too narrow).
//! - `zebra`: alternate row backgrounds (default true).
//! - `tree`: render the filtered/sorted process list as a parent/child tree
//!   using `ProcessInfo::parent_pid` (default false). Orphans and
//!   self-parented processes are roots; siblings keep the kernel's order.
//!
//! Search: when a filter is active the query substring in the Name column is
//! highlighted (accent background). Kill highlighting needs a kernel-side
//! "pending kill" state that the read-only widget contract does not expose;
//! selection keeps its accent style (see `docs/widgets.md`).
//!
//! The implementation is split by concern: [`options`] (column policy and
//! segments), [`tree`] (parent/child order), [`render`] (entry point and
//! viewport) and [`paint`] (cells and search highlight). The shared column
//! drop ladder and command/user text live in `xtop-widget-core::processes`.
//! Only [`render`] is public.

mod options;
mod paint;
mod render;
mod tree;

pub use render::render;

#[cfg(test)]
mod tests;
