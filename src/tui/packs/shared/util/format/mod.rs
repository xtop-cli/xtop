//! Human-readable formatting for the widget rows and titles.

mod bytes;
mod rates;
mod scalars;
mod usage;

#[allow(unused_imports)]
pub use bytes::scale_bytes;
pub use bytes::{format_bytes, format_bytes_short};
pub use rates::format_rate;
pub use scalars::{format_total_cpu, format_uptime, format_watts};
pub use usage::{format_used_free, format_used_over_total};
