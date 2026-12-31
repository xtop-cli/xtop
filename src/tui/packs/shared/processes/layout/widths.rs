//! Fixed column widths and limits (UX7.3).

/// Fixed column widths (UX7.3).
pub const PID_W: u16 = 7;
pub const CPU_W: u16 = 6;
pub const MEM_W: u16 = 10;
pub const USER_W: u16 = 9;
/// Minimum Command width before the column drops (UX9.4): the Command cell
/// is flexible — it takes the row remainder after Name's share — but never
/// below this floor.
pub const CMD_MIN: u16 = 10;
/// Name keeps at most this much of the row; the Command column gets the rest.
pub const NAME_MAX: u16 = 24;
/// Preferred spark width (UX9.4); degrades to [`SPARK_W_MIN`] when the row
/// cannot fit the wider spark.
pub const SPARK_W_MAX: u16 = 4;
/// Minimum spark width.
pub const SPARK_W_MIN: u16 = 2;
/// Minimum Name width before columns start dropping.
pub const NAME_MIN: u16 = 6;
