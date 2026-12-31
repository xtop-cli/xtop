//! Tests for release response parsing.

use super::fetch::{classify_http_status, split_http_code};
use super::ReleaseError;

#[test]
fn http_code_is_split_off_the_body() {
    let (body, code) = split_http_code(b"{\"ok\":true}\n200").expect("status");
    assert_eq!(body, b"{\"ok\":true}");
    assert_eq!(code, "200");
}

#[test]
fn not_found_status_is_classified_typed() {
    let (_, code) = split_http_code(b"Not Found\n404").expect("status");
    assert_eq!(code, "404");
    assert!(matches!(
        classify_http_status(code),
        Some(ReleaseError::NotFound)
    ));
    assert!(classify_http_status("200").is_none());
}
