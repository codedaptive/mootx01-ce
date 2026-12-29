// supports_float.rs: `Corpus::supports_float`, whether the default provider has a float lane.

use super::*;

impl Corpus {
    /// Whether this corpus's DEFAULT signal supports the dense float lane
    /// (float lane). True when `embed_float` returns a vector rather than erroring.
    /// Probes with a single non-empty token so the answer reflects provider
    /// capability, not input.
    pub fn supports_float(&self) -> bool {
        let guard = match self.default_slot().handle.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        matches!(guard.provider().embed_float("x"), Ok(v) if !v.is_empty())
    }
}
