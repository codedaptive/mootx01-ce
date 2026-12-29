// autonomic_governor/topology_fact_counts.rs
//
// The `topology_fact_counts` function.

use std::collections::HashMap;

use locus_kit::drawer::Drawer;
use locus_kit::kg_fact::KGFact;

/// Each drawer's id (as stored) -> how many of `facts` name it as their source
/// drawer, ids compared lowercased. Every drawer has an entry, 0 when no fact
/// names it.
pub(super) fn topology_fact_counts(drawers: &[Drawer], facts: &[KGFact]) -> HashMap<String, usize> {
    let mut by_source: HashMap<String, usize> = HashMap::new();
    for fact in facts {
        *by_source.entry(fact.source_drawer_id.to_lowercase()).or_insert(0) += 1;
    }
    drawers.iter()
        .map(|d| (d.id.clone(), by_source.get(&d.id.to_lowercase()).copied().unwrap_or(0)))
        .collect()
}
