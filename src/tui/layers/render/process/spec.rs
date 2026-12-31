use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{ProcessColumn, Size, TableColumn};

pub(super) fn spec(column: ProcessColumn) -> TableColumn {
    let (title, width, align) = match column {
        ProcessColumn::Pid => ("PID", Some(Size::Fixed(7)), Align::Right),
        ProcessColumn::Name => ("NAME", None, Align::Left),
        ProcessColumn::User => ("USER", Some(Size::Fixed(10)), Align::Left),
        ProcessColumn::Cpu => ("CPU%", Some(Size::Fixed(6)), Align::Right),
        ProcessColumn::Memory => ("MEM", Some(Size::Fixed(9)), Align::Right),
        ProcessColumn::State => ("STATE", Some(Size::Fixed(8)), Align::Left),
        ProcessColumn::Threads => ("THR", Some(Size::Fixed(5)), Align::Right),
        ProcessColumn::Spark => ("CPU", Some(Size::Fixed(10)), Align::Left),
        ProcessColumn::Command => ("COMMAND", None, Align::Left),
    };
    TableColumn {
        title: title.to_string(),
        width,
        align,
    }
}
