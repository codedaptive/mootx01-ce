use std::sync::Arc;

use super::FilesystemBackend;
use crate::backend::QueueClaimGate;

impl FilesystemBackend {
    pub fn with_claim_gate(mut self, gate: Arc<dyn QueueClaimGate>) -> Self {
        self.claim_gate = Some(gate);
        self
    }
}
