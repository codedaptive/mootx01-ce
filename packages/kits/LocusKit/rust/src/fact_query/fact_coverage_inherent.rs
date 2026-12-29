use super::*;

impl FactCoverage { pub fn unavailable() -> Self { Self { legacy_unknown: 1, complete: false, ..Self::default() } } }
