use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Terminal;

use crate::tui::packs::shared::chart::legacy_chart;

use super::canvas::pts;

#[test]
fn legacy_chart_paints_the_top_border_and_series() {
    let data = pts(&[10.0, 50.0, 90.0]);
    let mut term = Terminal::new(TestBackend::new(16, 4)).expect("test backend terminal");
    term.draw(|frame| {
        let dataset = Dataset::default()
            .marker(ratatui::symbols::Marker::Dot)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(ratatui::style::Color::Rgb(32, 32, 32)))
            .data(&data);
        legacy_chart(
            frame,
            Rect::new(0, 0, 16, 4),
            vec![dataset],
            [0.0, 2.0],
            [0.0, 100.0],
            vec!["0%".into(), "50%".into(), "100%".into()],
            ratatui::style::Color::Rgb(128, 128, 128),
        );
    })
    .expect("legacy chart render");
    let text = term
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(text.contains('─'), "top divider drawn: {text}");
    assert!(text.contains('%'), "axis labels drawn: {text}");
}
