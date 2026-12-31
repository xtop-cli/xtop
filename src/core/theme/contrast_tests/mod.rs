//! Tests for the contrast engine: WCAG helpers, the load-time normalizer and
//! the shipped theme invariants. Split by scenario; the module is a child of
//! `contrast` and can use its helpers through the contrast re-exports.

mod normalizer;
mod paris;
mod report;
mod shipped;
mod support;
mod wcag;
