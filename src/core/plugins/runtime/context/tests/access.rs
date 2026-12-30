use crate::core::plugins::runtime::capability::PluginCapability;

use super::fake_host::FakeHost;
use super::samples::{ctx, deny_err, process};

#[test]
fn read_methods_are_denied_without_read_system_info() {
    let mut host = FakeHost::new(vec![]);
    let context = ctx(
        &mut host,
        vec![
            PluginCapability::KillProcesses,
            PluginCapability::ModifyConfig,
        ],
    );

    let snapshot = context.snapshot().unwrap_err();
    assert!(deny_err(snapshot).contains("ReadSystemInfo"));

    let system_info = context.system_info().unwrap_err();
    assert!(deny_err(system_info).contains("ReadSystemInfo"));

    let top = context.top_processes(3).unwrap_err();
    assert!(deny_err(top).contains("ReadSystemInfo"));
}

#[test]
fn read_methods_succeed_with_read_system_info() {
    let mut host = FakeHost::new(vec![process(1, 1.0)]);
    let context = ctx(&mut host, vec![PluginCapability::ReadSystemInfo]);

    assert!(context.snapshot().is_ok());
    assert!(context.system_info().is_ok());
    assert!(context.top_processes(3).is_ok());
}
