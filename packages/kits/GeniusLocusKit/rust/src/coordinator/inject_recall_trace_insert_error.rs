use super::*;

impl EstateCoordinator {
    #[cfg(any(test, feature = "test-seams"))]
    pub fn inject_recall_trace_insert_error(&self, msg: Option<String>, recalled_at_millis: Option<i64>) {
        *self.test_force_recall_trace_insert_error.borrow_mut() = msg.map(|msg| (msg, recalled_at_millis));
    }
}
