use xtop_layer_api::scene::{Size, SplitChild};

/// Allocate `total` cells among split children, returning exact lengths.
pub(crate) fn allocate(children: &[SplitChild], total: u16) -> Vec<u16> {
    let total = total as i64;
    if children.is_empty() {
        return Vec::new();
    }
    let mut sizes: Vec<i64> = children
        .iter()
        .map(|child| match child.size {
            Size::Fixed(value) => value as i64,
            Size::Percent(percent) => total * percent.min(100) as i64 / 100,
            Size::Fill => child.min.unwrap_or(0) as i64,
        })
        .collect();
    for (size, child) in sizes.iter_mut().zip(children) {
        let min = child.min.unwrap_or(0) as i64;
        let max = child.max.unwrap_or(u16::MAX) as i64;
        *size = (*size).clamp(min.min(total), max.max(min));
    }
    let mut sum: i64 = sizes.iter().sum();
    if sum < total {
        let mut remaining = total - sum;
        let fills: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, child)| matches!(child.size, Size::Fill))
            .map(|(index, _)| index)
            .collect();
        while remaining > 0 && sum < total && !fills.is_empty() {
            let mut progressed = false;
            for &index in &fills {
                if remaining == 0 {
                    break;
                }
                let max = children[index].max.unwrap_or(u16::MAX) as i64;
                if sizes[index] < max {
                    sizes[index] += 1;
                    remaining -= 1;
                    sum += 1;
                    progressed = true;
                }
            }
            if !progressed {
                if let Some(slot) = sizes.last_mut() {
                    *slot += remaining;
                    remaining = 0;
                }
            }
        }
        if remaining > 0 {
            if let Some(slot) = sizes.last_mut() {
                *slot += remaining;
            }
        }
    } else if sum > total {
        let mut excess = sum - total;
        let order: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, child)| matches!(child.size, Size::Fill))
            .map(|(index, _)| index)
            .chain((0..children.len()).rev())
            .collect();
        for index in order {
            if excess == 0 {
                break;
            }
            let min = (children[index].min.unwrap_or(0) as i64).min(total);
            let reducible = (sizes[index] - min).max(0);
            let cut = reducible.min(excess);
            sizes[index] -= cut;
            excess -= cut;
        }
    }
    sizes
        .into_iter()
        .map(|size| size.clamp(0, u16::MAX as i64) as u16)
        .collect()
}
