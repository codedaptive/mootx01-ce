// EstateCoordinator::configure_signal_log: sets or clears an estate's recall signal log.

use crate::handle::EstateHandle;
use crate::EstateCoordinator;

impl EstateCoordinator {
    /// Configure (or, with `None` or an empty path, clear) the recall signal
    /// log for `handle`: the file the Ranker appends to on every scored
    /// recall and the run id (`config.json` `signal_log_run`) its query
    /// headers carry. The host reads both from the product settings
    /// (`config.json` `signal_log`).
    pub fn configure_signal_log(&self, handle: &EstateHandle, path: Option<String>, run_id: Option<String>) {
        let mut logs = self.signal_logs.borrow_mut();
        match path {
            Some(p) if !p.is_empty() => { logs.insert(*handle, (p, run_id)); }
            _ => { logs.remove(handle); }
        }
    }
}
