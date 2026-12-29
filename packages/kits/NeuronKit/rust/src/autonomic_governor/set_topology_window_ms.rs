use super::AutonomicGovernor;

impl AutonomicGovernor {
    pub fn set_topology_window_ms(&mut self, window_ms: u64) {
        self.topology_window_ms = window_ms;
        self.topology_window.read_secs = None;
    }
}
