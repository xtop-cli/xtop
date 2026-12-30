//! Candidate column sets in drop-ladder preference order.

use super::column::Column;
use super::cpu_columns::CpuColumns;
use super::widths::{SPARK_W_MAX, SPARK_W_MIN};

/// Build the candidate rows in preference order.
pub(super) fn candidates(
    mode: CpuColumns,
    show_memory: bool,
    show_user: bool,
    show_cmd: bool,
) -> Vec<(Vec<Column>, u16)> {
    let cpu_cols = mode.cpu_cols();
    let cpu_solo = mode.cpu_solo();
    // Optional columns in row order (all right of the cpu columns).
    let mut extras: Vec<Column> = Vec::new();
    if show_memory {
        extras.push(Column::Mem);
    }
    if show_user {
        extras.push(Column::User);
    }
    if show_cmd {
        extras.push(Column::Command);
    }

    // Candidate rows in preference order. `(cols, spark_w)`: the spark's
    // own width degrades from 4 to 2 before a column is dropped.
    let mut variants: Vec<(Vec<Column>, u16)> = Vec::new();
    for cut in (0..=extras.len()).rev() {
        for spark_w in [SPARK_W_MAX, SPARK_W_MIN] {
            let mut cols = vec![Column::Pid, Column::Name, Column::Spark];
            cols.extend(cpu_cols.iter().copied());
            cols.extend(extras[..cut].iter().copied());
            variants.push((cols, spark_w));
        }
    }
    if mode == CpuColumns::Both {
        // The total-basis column yields before the spark…
        variants.push((
            vec![Column::Pid, Column::Name, Column::CpuCore, Column::CpuTotal],
            0,
        ));
        // …and then the spark yields before the core column.
        for spark_w in [SPARK_W_MAX, SPARK_W_MIN] {
            variants.push((
                vec![Column::Pid, Column::Name, Column::Spark, Column::CpuCore],
                spark_w,
            ));
        }
    }
    variants.push((vec![Column::Pid, Column::Name, cpu_solo], 0));
    variants.push((vec![Column::Pid, cpu_solo], 0));
    variants.push((vec![Column::Pid], 0));
    variants
}
