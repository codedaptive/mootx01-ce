use super::Corpus;
use queuekit::QueueClaimGate;
use std::sync::Arc;

impl Corpus {
    pub fn with_claim_gate(mut self, gate: Arc<dyn QueueClaimGate>) -> Self {
        self.claim_gate = Some(gate);
        self
    }
}
