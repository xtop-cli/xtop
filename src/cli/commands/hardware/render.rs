//! Top-level hardware inventory rendering.

use super::devices::print_devices;
use super::identity::print_identity;
use super::memory::print_memory;

pub(super) fn print_hardware(hardware: &sinf::hardware::Hardware) {
    print_identity(hardware);
    print_memory(hardware);
    print_devices(hardware);
}
