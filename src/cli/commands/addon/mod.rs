//! `xtop addon`: manage catalog assets and installed runtime addons.

mod actions;
mod catalog;
mod catalog_flow;
mod dispatch;
mod execute;
mod inspect;
mod install;
mod label;
mod path;
mod remove;
mod typed;

pub(crate) use dispatch::addon_command;
pub(super) use label::addon_actions_label;
pub(crate) use typed::typed_command;
