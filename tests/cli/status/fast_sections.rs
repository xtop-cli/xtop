use crate::support::xtop;

#[test]
fn all_section_queries_return_only_their_key() {
    let cases = [
        ("host", "host"),
        ("cpu", "cpu"),
        ("memory", "memory"),
        ("swap", "swap"),
        ("load", "load"),
        ("uptime", "uptime_seconds"),
        ("disks", "disks"),
        ("disk-io", "disk_io"),
        ("network", "networks"),
        ("battery", "batteries"),
        ("gpu", "gpus"),
        ("routes", "routes"),
        ("dns", "dns_servers"),
    ];
    for (section, key) in cases {
        let out = xtop()
            .args(["status", section, "--json"])
            .output()
            .expect("run section");
        assert!(
            out.status.success(),
            "status {section} stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).expect("section JSON");
        assert_eq!(value["schema"], 1);
        assert_eq!(value["kind"], "status");
        assert!(value.get(key).is_some(), "status {section} missing {key}");
        for other in ["memory", "cpu", "disks", "networks", "gpus", "host"] {
            if other != key {
                assert!(value.get(other).is_none(), "status {section} leaks {other}");
            }
        }
    }
}

#[test]
fn host_section_reports_identity() {
    let out = xtop()
        .args(["status", "host", "--json"])
        .output()
        .expect("run host");
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(value["host"]["os"].is_string());
    assert!(value["host"]["kernel"].is_string());
}
