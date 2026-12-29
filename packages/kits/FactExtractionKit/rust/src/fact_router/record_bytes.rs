use super::{signal_byte, FactRouterGroup, RecordBytes};
use std::collections::BTreeMap;

/// A record's score bytes and trusted spans from its spans' calibrated
/// probabilities: per (variant, template) the byte of the highest probability
/// over the spans, per template the index of the span where the trusted
/// variant's is highest (the first on ties) with that probability. A span
/// that does not score a
/// template is skipped for it. `probabilities`: variant → per span (record
/// order) → template → probability. Swift: `FactFinderRouter.recordBytes`.
pub fn record_bytes(probabilities: &BTreeMap<String, Vec<BTreeMap<String, f64>>>, group: &FactRouterGroup) -> RecordBytes {
    let mut bytes = BTreeMap::new();
    let mut spans = BTreeMap::new();
    let mut trusted_probabilities = BTreeMap::new();
    for variant in &group.variants {
        let Some(per_span) = probabilities.get(variant) else { continue };
        let mut best: BTreeMap<&String, (usize, f64)> = BTreeMap::new();
        for (index, by_template) in per_span.iter().enumerate() {
            for (template, p) in by_template {
                if best.get(template).map_or(true, |(_, b)| *p > *b) {
                    best.insert(template, (index, *p));
                }
            }
        }
        for (template, (index, p)) in &best {
            if group.trusted.get(*template) == Some(variant) {
                spans.insert((*template).clone(), *index);
                trusted_probabilities.insert((*template).clone(), *p);
            }
        }
        bytes.insert(variant.clone(), best.into_iter().map(|(t, (_, p))| (t.clone(), signal_byte(p))).collect());
    }
    RecordBytes { bytes, trusted_spans: spans, trusted_probabilities }
}
