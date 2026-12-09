//! Unit tests for `xtop update` parsing and version comparison.

use super::options::{parse_options, MethodChoice};
use super::version::is_newer;

#[test]
fn version_comparison_handles_release_tags() {
    assert!(is_newer("0.1.1", "0.1.0"));
    assert!(!is_newer("0.1.0", "0.1.0"));
    assert!(!is_newer("v0.1.0", "0.2.0"));
    assert!(is_newer("v1.0.0", "0.9.9"));
}

#[test]
fn method_parser_accepts_all_names() {
    for value in ["auto", "xpm", "pacman", "cargo", "binary"] {
        let options = parse_options(&["--method".into(), value.into()]).expect("options");
        match value {
            "auto" => assert_eq!(options.method, MethodChoice::Auto),
            "xpm" => assert_eq!(options.method, MethodChoice::Xpm),
            "pacman" => assert_eq!(options.method, MethodChoice::Pacman),
            "cargo" => assert_eq!(options.method, MethodChoice::Cargo),
            "binary" => assert_eq!(options.method, MethodChoice::Binary),
            _ => unreachable!(),
        }
    }
}
