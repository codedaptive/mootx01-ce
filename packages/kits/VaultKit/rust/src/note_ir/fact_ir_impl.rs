use super::fact_ir::FactIR;

impl FactIR {
    /// Construct a fact with no validity window and no confidence —
    /// the bare s/p/o triple.
    pub fn new(
        subject: impl Into<String>,
        predicate: impl Into<String>,
        object: impl Into<String>,
    ) -> Self {
        Self {
            subject: subject.into(),
            predicate: predicate.into(),
            object: object.into(),
            valid_from: None,
            valid_to: None,
            confidence: None,
        }
    }
}
