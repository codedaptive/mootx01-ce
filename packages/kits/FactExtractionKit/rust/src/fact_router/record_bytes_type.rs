use std::collections::BTreeMap;

/// A record's scores as the router reads them. Swift: the tuple
/// `FactFinderRouter.recordBytes` returns.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordBytes {
    /// Variant → template → the byte of its best probability over the spans.
    pub bytes: BTreeMap<String, BTreeMap<String, u8>>,
    /// Template → the span with the trusted variant's best probability.
    pub trusted_spans: BTreeMap<String, usize>,
    /// Template → that probability.
    pub trusted_probabilities: BTreeMap<String, f64>,
}
