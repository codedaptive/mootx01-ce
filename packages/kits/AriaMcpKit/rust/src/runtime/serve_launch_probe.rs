use std::sync::{Arc, Mutex, PoisonError};

use crate::estate_host::launch_step::LaunchStep;

type Probe = Arc<dyn Fn(&LaunchStep) + Send + Sync>;

static SERVE_LAUNCH_PROBE: Mutex<Option<Probe>> = Mutex::new(None);

pub fn install_serve_launch_probe(probe: Probe) {
    *SERVE_LAUNCH_PROBE.lock().unwrap_or_else(PoisonError::into_inner) = Some(probe);
}

pub(super) fn apply_serve_launch_probe(host: &mut crate::estate_host::EstateHost) {
    let installed = SERVE_LAUNCH_PROBE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(probe) = installed.as_ref() {
        host.set_launch_probe(Arc::clone(probe));
    }
}
