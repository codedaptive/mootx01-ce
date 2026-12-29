use super::{route_bin, FactRoutedTemplate, FactRouterGroup, FactRouterOutput, FactRouterThresholdMode};
use std::collections::{BTreeMap, BTreeSet};

/// One record's routing in `group`. `bytes`: variant → template → the
/// record's score byte; the templates scored are the keys any variant gives.
/// Swift: `FactFinderRouter.route`.
pub fn route_record(
    bytes: &BTreeMap<String, BTreeMap<String, u8>>,
    trusted_spans: &BTreeMap<String, usize>,
    group: &FactRouterGroup,
    mode: FactRouterThresholdMode,
    ceiling: usize,
) -> FactRouterOutput {
    let scored: BTreeSet<&String> =
        bytes.values().flat_map(|by_t| by_t.keys()).filter(|t| group.trusted.contains_key(*t)).collect();
    let mut bins = BTreeMap::new();
    let mut candidates: Vec<(usize, FactRoutedTemplate)> = Vec::new();
    for (index, template) in group.templates.iter().enumerate() {
        if !scored.contains(template) {
            continue;
        }
        let by_variant: BTreeMap<String, u8> = group
            .variants
            .iter()
            .map(|v| (v.clone(), bytes.get(v).and_then(|by_t| by_t.get(template)).copied().unwrap_or(0)))
            .collect();
        match route_bin(template, &by_variant, group, mode) {
            Some((bin, sort)) => {
                bins.insert(template.clone(), Some(bin));
                candidates.push((
                    index,
                    FactRoutedTemplate {
                        template: template.clone(),
                        bin,
                        sort,
                        trusted_span: trusted_spans.get(template).copied(),
                    },
                ));
            }
            None => {
                bins.insert(template.clone(), None);
            }
        }
    }
    candidates.sort_by(|(ia, a), (ib, b)| a.bin.cmp(&b.bin).then(b.sort.cmp(&a.sort)).then(ia.cmp(ib)));
    candidates.truncate(ceiling);
    let mut bitmaps = [0i64; 3];
    for (index, routed) in &candidates {
        bitmaps[routed.bin as usize - 1] |= 1i64 << index;
    }
    FactRouterOutput { bins, send: candidates.into_iter().map(|(_, r)| r).collect(), bitmaps }
}
