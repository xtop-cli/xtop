use super::unknown::{report_unknown_widget, REPORTED_UNKNOWN_WIDGETS};
use std::collections::HashSet;
use std::sync::Mutex;

#[test]
fn unknown_widget_warns_once_per_name() {
    // Reset the process-wide set so this test is order-independent.
    REPORTED_UNKNOWN_WIDGETS
        .set(Mutex::new(HashSet::new()))
        .ok();
    // First report of a name returns true (a warning is emitted)...
    assert!(report_unknown_widget("ghost"));
    // ...every later report of the same name is silent.
    assert!(!report_unknown_widget("ghost"));
    // A different name still warns.
    assert!(report_unknown_widget("phantom"));
}
