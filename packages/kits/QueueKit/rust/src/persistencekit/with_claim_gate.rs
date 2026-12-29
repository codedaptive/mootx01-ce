use std::sync::Arc;

use super::PersistenceKitBackend;
use crate::backend::QueueClaimGate;

impl PersistenceKitBackend {
    pub fn with_claim_gate(mut self, gate: Arc<dyn QueueClaimGate>) -> Self {
        self.claim_gate = Some(gate);
        self
    }
}
