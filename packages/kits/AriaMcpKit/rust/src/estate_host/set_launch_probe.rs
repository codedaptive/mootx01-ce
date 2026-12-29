//! `EstateHost::set_launch_probe`: the launch-order test seam. Compiled only
//! under the dev-only `test-seams` feature.

use std::sync::Arc;

use super::launch_step::LaunchStep;
use super::EstateHost;

impl EstateHost {
    /// Test seam: `probe` is called with each [`LaunchStep`] as `start` takes
    /// it, on the thread that calls `start`. It also sees each worker that
    /// `add_test_worker` spawns on a running host, on the calling thread. Set
    /// it before `start`; a probe set later sees only the steps still to come.
    pub fn set_launch_probe(&mut self, probe: Arc<dyn Fn(&LaunchStep) + Send + Sync>) {
        self.launch_probe = Some(probe);
    }
}
