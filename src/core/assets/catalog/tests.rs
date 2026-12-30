use super::*;

fn minimal() -> String {
    r#"{
      "schema": 1,
      "catalog_version": "1.0.0",
      "generated": "2026-11-20",
      "themes": [{
        "id": "x", "name": "x", "version": "1.0.0", "author": "Xscriptor",
        "license": "GPL-3.0-or-later", "file": "x.jsonc",
        "url": "https://example.invalid/x.jsonc", "sha256": ""
      }],
      "layouts": [{
        "id": "dashboard", "name": "Dashboard", "category": "mode",
        "version": "1.0.0", "author": "Xscriptor",
        "license": "GPL-3.0-or-later", "file": "dashboard.jsonc",
        "url": "https://example.invalid/dashboard.jsonc", "sha256": ""
      }]
    }"#
    .to_string()
}

#[test]
fn parses_and_finds_by_id_or_name() {
    let catalog = Catalog::parse(minimal().as_bytes()).expect("catalog");
    assert_eq!(catalog.find_theme("X").unwrap().id, "x");
    assert_eq!(catalog.find_layout("dashboard").unwrap().name, "Dashboard");
    assert!(catalog.find_theme("missing").is_none());
}

#[test]
fn rejects_path_traversal_in_file_names() {
    let json = minimal().replace("\"file\": \"x.jsonc\"", "\"file\": \"../x.jsonc\"");
    let error = Catalog::parse(json.as_bytes()).unwrap_err().to_string();
    assert!(error.contains("unsafe file name"));
}

#[test]
fn rejects_duplicate_ids() {
    let json = minimal().replace(
        "\"themes\": [{",
        "\"themes\": [{\n            \"id\": \"x\", \"name\": \"dup\", \"version\": \"1.0.0\", \"author\": \"A\", \"license\": \"L\", \"file\": \"dup.jsonc\", \"url\": \"https://example.invalid/dup\", \"sha256\": \"\"\n          }, {",
    );
    let error = Catalog::parse(json.as_bytes()).unwrap_err().to_string();
    assert!(error.contains("duplicate theme id"));
}

#[test]
fn rejects_unknown_schema() {
    let json = minimal().replace("\"schema\": 1", "\"schema\": 2");
    let error = Catalog::parse(json.as_bytes()).unwrap_err().to_string();
    assert!(error.contains("unsupported catalog schema"));
}
