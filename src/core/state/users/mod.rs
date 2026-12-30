//! Uid → login-name resolution for the processes view (UX9.1).
//!
//! `ProcessInfo::user_id` carries the numeric uid; the processes widget wants
//! to show the real user name. That mapping is a *display* concern, so it
//! lives here (kernel state), not in the data model. The table comes from
//! `sinf::user::Users` (passwd/getpwent on unix, Directory Services on macOS,
//! local accounts on Windows); `/etc/passwd` parsing remains as a fallback
//! when the library cannot read the platform table.
//!
//! The fallback parser accepts the standard 7-field `passwd(5)` format and
//! skips anything malformed: blank lines, `#` comments and entries without a
//! valid numeric uid or a user name are ignored. When the same uid appears
//! more than once, the last entry wins.

mod table;
#[cfg(test)]
mod tests;

pub use table::Users;
