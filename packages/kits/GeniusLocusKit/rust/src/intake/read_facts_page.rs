use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;

use super::FactsBackfillRan;
use crate::coordinator::GeniusLocusKitError;

pub(crate) fn read_facts_page(estate: &Estate, after: Option<&str>, page_size: usize, now_ms: i64)
    -> Result<FactsBackfillRan, GeniusLocusKitError> {
    let page = estate.active_drawers_after(after, page_size)
        .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
            reason: format!("backfill_ssc_facts: active_drawers_after failed: {e}"),
        })?;
    let next = page.last().filter(|_| page.len() >= page_size).map(|last| last.id.clone());
    let cap = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    Ok(FactsBackfillRan { facts: page_facts(&page, cap), drawers: page.len(), next, gave_way: false, now_ms })
}

fn page_facts(page: &[Drawer], cap: usize) -> Vec<(String, String)> {
    let owing: Vec<&Drawer> = page.iter().filter(|d| d.ssc_facts.is_none() && !d.content.is_empty()).collect();
    let mut found = Vec::new();
    for chunk in owing.chunks(cap) {
        let facts: Vec<Option<String>> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|d| scope.spawn(|| crate::brain::enrichment_stage::facts(&d.content)))
                .collect();
            handles.into_iter().map(|h| h.join().expect("facts worker")).collect()
        });
        found.extend(chunk.iter().zip(facts).filter_map(|(drawer, value)| value.map(|value| (drawer.id.clone(), value))));
    }
    found
}
