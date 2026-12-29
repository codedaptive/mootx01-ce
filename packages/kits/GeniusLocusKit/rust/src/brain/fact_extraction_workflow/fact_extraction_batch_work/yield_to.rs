use super::FactExtractionBatchWork;

impl FactExtractionBatchWork {
    pub(crate) fn yield_to(&mut self, gate: crate::ForegroundGate) {
        self.yield_gate = Some(gate);
    }
}
