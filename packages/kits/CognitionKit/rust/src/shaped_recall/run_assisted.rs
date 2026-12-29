//! Assisted recall: a stored-signal read steering a balanced shaped recall.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::signal_read::{SignalReadRequest, SignalReadResult};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;

use crate::error::RecipeRunError;

use super::{run, AssistedRecallReceipt, ShapedRecallOutput};

/// Assisted recall: a stored-signal read steers a balanced shaped recall.
/// `now` (epoch milliseconds) reaches two places. The `query_signal` calls pass it
/// to GLK `query_signal`, which discards it. The recall leg passes it through
/// `run` to GLK `recall_scored`, which uses it (cross-encoder idle release, lane
/// dispatch, fetch-cache window).
// AriaMcpKit calls it positionally (rust/src/v2/recall_lens/execute_shaped_recall.rs); a parameter struct would change that cross-kit API.
#[allow(clippy::too_many_arguments)]
pub fn run_assisted(coord: &EstateCoordinator, handle: &EstateHandle, query: &str,
    preset: &str, scope: genius_locus_kit::signal_read::SignalScope, filter: Filter,
    limit: usize, now: i64, node_names: &std::collections::HashMap<String, (String, String)>,
    frontier_k: Option<usize>) -> Result<(ShapedRecallOutput, AssistedRecallReceipt), RecipeRunError> {
    use genius_locus_kit::signal_read::{SignalSelector, SignalKind};
    use std::collections::{BTreeSet, HashMap};
    let mut selected: Option<SignalReadResult> = None;
    let mut expanded = query.to_string();
    if preset == "lexicon_expanded" {
        let mut terms = BTreeSet::new();
        let original: BTreeSet<_> = query.split_whitespace().collect();
        for seed in original.iter().take(8) {
            if let Ok(read) = coord.query_signal(handle, SignalReadRequest {
                query: seed.to_string(), signal: SignalSelector { kind: SignalKind::Lexicon, model: "ppmi".into(), scope: scope.clone() },
                mode: "only".into(), filter: filter.clone(), limit: 32, budget: Some(32),
            }, now) {
                if read.read_receipt.availability == "available" {
                    if selected.as_ref().is_some_and(|previous| previous.read_receipt.generation != read.read_receipt.generation) {
                        selected = None; terms.clear(); break;
                    }
                    for item in &read.items { terms.insert(item.content.clone()); }
                    selected = Some(read);
                }
            }
        }
        let (mut count, mut bytes) = (0, 0);
        for term in terms {
            let size = term.len() + 1;
            if original.contains(term.as_str()) || count >= 8 || bytes + size > 256 { continue; }
            expanded.push(' '); expanded.push_str(&term); count += 1; bytes += size;
        }
    } else {
        selected = coord.query_signal(handle, SignalReadRequest {
            query: query.into(), signal: SignalSelector { kind: if preset == "topic_routed" { SignalKind::Topic } else { SignalKind::Centroid },
                model: if preset == "topic_routed" { "nmf" } else { "arctic" }.into(), scope },
            mode: "only".into(), filter: filter.clone(), limit: 3, budget: frontier_k.map(|v| v.clamp(1, 256)),
        }, now).ok();
    }
    let available = selected.as_ref().is_some_and(|read| read.read_receipt.availability == "available");
    let mut output = run(coord, handle, &expanded, "balanced", filter,
        if available { limit.clamp(64, 256) } else { limit }, now, node_names, frontier_k)?;
    if available && preset != "lexicon_expanded" {
        let mut ranks: HashMap<String, usize> = HashMap::new();
        for (rank, item) in selected.as_ref().unwrap().items.iter().take(3).enumerate() {
            let ids = item.topic.as_ref().map(|topic| topic.member_source_ids.clone()).unwrap_or_else(||
                item.container.as_ref().map(|c| c.representative_sources.iter().map(|s| s.id.clone()).collect()).unwrap_or_default());
            for id in ids { ranks.entry(id).and_modify(|old| *old = (*old).min(rank)).or_insert(rank); }
        }
        for (index, source) in output.matches.iter_mut().enumerate() {
            source.score = 1.0 / (61 + index) as f64 + ranks.get(&source.id).map(|rank| 0.35 / (61 + *rank) as f64).unwrap_or(0.0);
        }
        output.matches.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
    }
    output.matches.truncate(limit); output.applied_preset = preset.into();
    Ok((output, AssistedRecallReceipt { preset: preset.into(), status: if available { "applied" } else { "unavailable" }.into(),
        fallback: if available { "none" } else { "balanced" }.into(), read_receipt: selected.map(|read| read.read_receipt) }))
}
