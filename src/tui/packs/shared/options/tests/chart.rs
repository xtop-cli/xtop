use serde_json::json;

use crate::tui::packs::shared::options::CpuChart;

#[test]
fn cpu_chart_falls_back_to_average() {
    assert_eq!(CpuChart::from_options(None, "chart"), CpuChart::Average);
    assert_eq!(
        CpuChart::from_options(Some(&json!({})), "chart"),
        CpuChart::Average
    );
    assert_eq!(
        CpuChart::from_options(Some(&json!({ "chart": "average" })), "chart"),
        CpuChart::Average
    );
    assert_eq!(
        CpuChart::from_options(Some(&json!({ "chart": "per-core" })), "chart"),
        CpuChart::PerCore
    );
    assert_eq!(
        CpuChart::from_options(Some(&json!({ "chart": 42 })), "chart"),
        CpuChart::Average
    );
}
