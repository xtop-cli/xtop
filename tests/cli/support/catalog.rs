use std::fs;
use std::path::{Path, PathBuf};

/// Build a local catalog fixture (one theme, one layout) whose URLs point at
/// files in `dir`. Returns the catalog path.
pub fn catalog_fixture(dir: &Path) -> PathBuf {
    use sha2::{Digest, Sha256};

    fs::create_dir_all(dir).expect("create test dir");

    let palette = r##"["#000000","#111111","#222222","#333333","#444444","#555555","#666666","#777777","#888888","#999999","#aaaaaa","#bbbbbb","#cccccc","#dddddd","#eeeeee","#ffffff"]"##;
    let theme = format!(
        r##"{{"name":"test-theme","background":"#000000","foreground":"#ffffff","palette":{palette}}}"##
    );
    let theme_path = dir.join("test-theme.jsonc");
    fs::write(&theme_path, &theme).expect("write theme");
    let sha = format!("{:x}", Sha256::digest(theme.as_bytes()));

    let layout = r#"{"name":"Test Layout","root":{"direction":"vertical","areas":[{"widget":"cpu","size":"*"}]}}"#;
    let layout_path = dir.join("test-layout.jsonc");
    fs::write(&layout_path, layout).expect("write layout");
    let layout_sha = format!("{:x}", Sha256::digest(layout.as_bytes()));

    let catalog = format!(
        r#"{{
  "schema": 1,
  "catalog_version": "1.0.0",
  "generated": "2026-11-20",
  "base": {{ "theme": "x", "layout": "dashboard" }},
  "themes": [
    {{
      "id": "test-theme",
      "name": "test-theme",
      "version": "1.0.0",
      "author": "Test",
      "license": "GPL-3.0-or-later",
      "file": "test-theme.jsonc",
      "url": "{}",
      "sha256": "{}"
    }},
    {{
      "id": "x",
      "name": "x",
      "version": "1.0.0",
      "author": "Xscriptor",
      "license": "GPL-3.0-or-later",
      "file": "x.jsonc",
      "url": "{}",
      "sha256": ""
    }}
  ],
  "layouts": [
    {{
      "id": "dashboard",
      "name": "Dashboard",
      "category": "mode",
      "version": "1.0.0",
      "author": "Xscriptor",
      "license": "GPL-3.0-or-later",
      "file": "dashboard.jsonc",
      "url": "{}",
      "sha256": ""
    }},
    {{
      "id": "test-layout",
      "name": "Test Layout",
      "category": "custom",
      "version": "1.0.0",
      "author": "Test",
      "license": "GPL-3.0-or-later",
      "file": "test-layout.jsonc",
      "url": "{}",
      "sha256": "{}"
    }}
  ]
}}"#,
        theme_path.display(),
        sha,
        theme_path.display(),
        theme_path.display(),
        layout_path.display(),
        layout_sha
    );
    let catalog_path = dir.join("catalog.json");
    fs::write(&catalog_path, catalog).expect("write catalog");
    catalog_path
}
