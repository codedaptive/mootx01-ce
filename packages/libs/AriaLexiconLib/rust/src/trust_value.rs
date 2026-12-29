use serde::{Deserialize, Serialize};

/// The seven named values of the `trust` adjective category, each with the
/// raw tier LocusKit stores in the adjective bitmap's trust field. An
/// undeclared raw names no value here: LocusKit's `Trust::from_raw` owns
/// that mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrustValue {
    Verbatim,
    Observed,
    Imported,
    Canonical,
    Derived,
    Proposed,
    Ambient,
}

#[cfg(test)]
#[path = "trust_value_tests.rs"]
mod tests;
