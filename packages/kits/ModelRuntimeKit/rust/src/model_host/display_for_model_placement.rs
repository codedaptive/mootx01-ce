use std::fmt;
use super::ModelPlacement;

impl fmt::Display for ModelPlacement {
    /// `<model>: requested <unit>, loaded on <unit>`, with ` (fallback: <reason>)`
    /// when it fell back: the log line's and the status's text, both ports.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: requested {}, loaded on {}", self.model, self.requested_unit.as_str(), self.unit.as_str())?;
        if let Some(reason) = &self.fallback_reason { write!(f, " (fallback: {reason})")?; }
        Ok(())
    }
}
