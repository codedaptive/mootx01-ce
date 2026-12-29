//! `Dispatcher`'s read accessors: its posture and the sticky recall test seam.

use crate::estate_posture::EstatePosture;

use super::Dispatcher;

impl Dispatcher {
    /// The posture this dispatcher serves under.
    pub fn posture(&self) -> EstatePosture {
        self.posture
    }

    /// Test seam: return the current sticky recall answer mode raw value.
    ///
    /// Exposes the session state's sticky Recall variant for dispatcher-level
    /// gate tests (modes_tests.rs test I). Not for production use.
    /// Note: not gated on #[cfg(test)] because integration tests in tests/
    /// compile against the library without the test feature flag.
    pub fn sticky_recall_answer_mode_for_test(&self) -> Option<&'static str> {
        self.mode_session_state.sticky_recall_answer_mode()
    }
}
