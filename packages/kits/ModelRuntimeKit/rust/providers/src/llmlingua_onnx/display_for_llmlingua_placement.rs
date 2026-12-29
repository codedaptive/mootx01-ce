use super::*;

impl std::fmt::Display for LLMLinguaPlacement {
    /// `llmlingua: requested <unit>, loaded on <unit>` with ` (fallback: <reason>)`
    /// when it fell back: the fact chain's placement line.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "llmlingua: requested {}, loaded on {}", self.requested_unit, self.unit)?;
        if let Some(reason) = &self.fallback_reason { write!(f, " (fallback: {reason})")?; }
        Ok(())
    }
}
