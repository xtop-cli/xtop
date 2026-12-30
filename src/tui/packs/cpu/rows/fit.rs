//! Column extra-cell fitting.

use crate::tui::packs::cpu::options::{BAR_MIN_WIDTH, FREQ_WIDTH, TEMP_WIDTH};

/// Which extras survive in a column of `col_w` (temperature drops before
/// frequency; the bar keeps at least [`BAR_MIN_WIDTH`] cells).
pub(crate) fn fit_extras(
    col_w: u16,
    prefix_w: u16,
    want_freq: bool,
    want_temp: bool,
) -> (bool, bool) {
    let mut freq = want_freq;
    let mut temp = want_temp;
    loop {
        let bar_w = col_w as i32
            - prefix_w as i32
            - if freq { 1 + FREQ_WIDTH as i32 } else { 0 }
            - if temp { 2 + TEMP_WIDTH as i32 } else { 0 };
        if bar_w >= BAR_MIN_WIDTH as i32 {
            return (freq, temp);
        }
        if temp {
            temp = false;
        } else if freq {
            freq = false;
        } else {
            return (false, false);
        }
    }
}
