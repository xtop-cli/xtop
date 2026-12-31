//! Network and disk rate baselines.

use super::SinfProvider;

impl SinfProvider {
    pub(super) fn update_rates(&mut self, elapsed: f64) {
        self.net_rx_speed.clear();
        self.net_tx_speed.clear();
        for (name, data) in self.networks.iter() {
            let name = name.to_string_lossy().to_string();
            let (rx, tx) = if elapsed > 0.0 {
                (
                    data.received() as f64 / elapsed,
                    data.transmitted() as f64 / elapsed,
                )
            } else {
                (0.0, 0.0)
            };
            self.net_rx_speed.insert(name.clone(), rx);
            self.net_tx_speed.insert(name, tx);
        }
        self.disk_read_speed.clear();
        self.disk_write_speed.clear();
        for disk in self.disks.iter() {
            let usage = disk.usage();
            let key = disk.mount_point().to_string_lossy().to_string();
            let (read, write) = if elapsed > 0.0 {
                (
                    usage.read_bytes as f64 / elapsed,
                    usage.written_bytes as f64 / elapsed,
                )
            } else {
                (0.0, 0.0)
            };
            self.disk_read_speed.insert(key.clone(), read);
            self.disk_write_speed.insert(key, write);
        }
    }
}
