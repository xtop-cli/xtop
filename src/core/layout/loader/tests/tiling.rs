use super::shipped::shipped_layouts;
use crate::core::layout::model::{LayoutConstraint, LayoutNode};

#[test]
fn test_detail_presets_split_coverage_full_tiling() {
    // UX8.5: no detail preset may leave an orphan band at the bottom of
    // any stack. The kernel maps Percentage(p) to p% of the WHOLE split
    // and Fill to "take the remainder", so a split tiles its parent
    // exactly iff either
    //   - a Fill sibling exists to absorb the leftover rows (Lengths may
    //     sit next to it; the percentage demand must stay below 100 or
    //     the Fill would starve to zero), or
    //   - the children are pure percentages that sum to exactly 100
    //     (a Length mixed in would over-claim, because percentages are
    //     measured against the full split, not the leftover).
    // Walk every split of every detail preset and enforce that rule.
    let mut failures: Vec<String> = Vec::new();
    for def in shipped_layouts()
        .iter()
        .filter(|layout| layout.name.starts_with("Detail "))
    {
        check_tiling(&def.root, &def.name, &mut failures);
    }
    assert!(
        failures.is_empty(),
        "detail presets must tile every split:\n{}",
        failures.join("\n")
    );
}

/// Recursive tiling check (see the test above for the rule).
fn check_tiling(node: &LayoutNode, layout: &str, failures: &mut Vec<String>) {
    let LayoutNode::Split { areas, .. } = node else {
        return;
    };
    if !areas.is_empty() {
        let mut pct_sum: u32 = 0;
        let mut fills = 0usize;
        let mut lengths = 0usize;
        for area in areas {
            match area.constraint {
                LayoutConstraint::Percentage(p) => pct_sum += u32::from(p),
                LayoutConstraint::Fill => fills += 1,
                LayoutConstraint::Length(_) => lengths += 1,
            }
        }
        if fills > 0 {
            // The Fill sibling absorbs the leftover; a 100% (or higher)
            // percentage demand would leave it nothing to absorb.
            if pct_sum >= 100 {
                failures.push(format!(
                    "{layout}: split with Fill siblings but percentages already claim {pct_sum}%"
                ));
            }
        } else if lengths > 0 || pct_sum != 100 {
            // Without a Fill, only pure percentages summing to 100 tile
            // the split exactly; a fixed Length shrinks the available
            // rows while percentages keep measuring the full split.
            failures.push(format!(
                "{layout}: no Fill sibling (lengths: {lengths}, percentages sum {pct_sum}%)"
            ));
        }
    }
    for area in areas {
        check_tiling(&area.node, layout, failures);
    }
}
