//! Command palette state logic (open/navigate/filter/execute pages).
//!
//! Lives in its own module to keep `AppState` focused; these functions only
//! touch public state fields, so they are plain `impl` additions.

mod addon_actions_page;
mod addons_page;
mod build;
mod effects_page;
mod geometry;
mod layouts_page;
mod main_page;
mod navigation;
mod plugins_page;
mod selection;
mod themes_page;
mod widgets_page;

pub(crate) use geometry::{list_area, popup_area, row_index};
