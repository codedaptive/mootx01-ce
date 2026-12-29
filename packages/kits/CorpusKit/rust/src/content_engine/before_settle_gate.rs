// before_settle_gate.rs: the test seam that runs a hook in a young-basis
// settle after it has decided to retrain and before it goes to the reindex
// gate, so a test can hold a settle in that window while another pass runs.
//
// Tests: rust/tests/integration/settle_gate_recheck_tests.rs.

use std::sync::Arc;

use super::CorpusContentEngine;

impl CorpusContentEngine {
    /// Test seam: `hook` runs in every young-basis settle that decided to
    /// retrain, just before its attempt at the reindex gate. `None` clears it.
    #[cfg(feature = "test-seams")]
    pub fn set_before_settle_gate(&self, hook: Option<Arc<dyn Fn() + Send + Sync>>) {
        if let Ok(mut slot) = self.before_settle_gate.lock() {
            *slot = hook;
        }
    }

    /// Runs the hook, if one is set, with its slot unlocked, so a hook that
    /// blocks holds no lock of the engine's.
    #[cfg(feature = "test-seams")]
    pub(super) fn run_before_settle_gate(&self) {
        let hook = self.before_settle_gate.lock().ok().and_then(|slot| slot.clone());
        if let Some(hook) = hook {
            hook();
        }
    }
}
