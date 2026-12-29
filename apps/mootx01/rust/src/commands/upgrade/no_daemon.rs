use super::*;

/// A control with no daemon behind it: never running, stop and start
/// succeed. Selected when no live resident serves the estate.
pub(super) struct NoDaemon;

impl DaemonControl for NoDaemon {
    fn is_running(&self) -> bool {
        false
    }
    fn stop(&self) -> bool {
        true
    }
    fn start(&self) -> bool {
        true
    }
}
