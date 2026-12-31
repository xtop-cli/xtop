//! BIOS, board and chassis output.

use super::format::option;

pub(super) fn print_identity(hardware: &sinf::hardware::Hardware) {
    if let Some(bios) = &hardware.bios {
        println!(
            "BIOS: {} {} ({})",
            option(&bios.vendor),
            option(&bios.version),
            option(&bios.release_date)
        );
    }
    if let Some(board) = &hardware.board {
        println!(
            "board: {} {} rev {}",
            option(&board.vendor),
            option(&board.name),
            option(&board.version)
        );
    }
    if let Some(chassis) = &hardware.chassis {
        println!(
            "chassis: {} {} serial {}",
            option(&chassis.vendor),
            option(&chassis.kind),
            option(&chassis.serial)
        );
    }
}
