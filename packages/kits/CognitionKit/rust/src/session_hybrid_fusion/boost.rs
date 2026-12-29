//! The temporal and speaker boosts applied over a ranked drawer list.

use locus_kit::drawer::Drawer;
use locus_kit::filter::Filter;
use locus_kit::provenance::Channel;

use super::{extract_temporal_window, is_self_reference_query};

// MARK: - Configuration constants

/// Maximum score delta a temporal window boost can contribute. Capped so the
/// boost acts as a tie-breaker between near-equal ranked drawers, never as a
/// primary re-orderer. Combined max with `SPEAKER_BOOST_MAX` is 0.006, below
/// the cross-group evidence gap at rank >= 36 (see module-level doc).
const TEMPORAL_BOOST_MAX: f64 = 0.003;

/// Maximum score delta a speaker-aware boost can contribute. Same bound as
/// `TEMPORAL_BOOST_MAX`; the two boosts are additive (max combined 0.006).
const SPEAKER_BOOST_MAX: f64 = 0.003;

/// RRF damping constant, k = 60 as in NeuronKit's HybridRecallEngine.
/// Base score at rank N = 1.0 / (N as f64 + RRF_K + 1.0).
const RRF_K: f64 = 60.0;

// MARK: - Boost application

/// Apply temporal and speaker boosts as a secondary sort key over the ranked
/// drawer list.
///
/// The primary sort key is the rank index in `drawers` (lower index = higher
/// relevance from hybridRecall or shaped recall). The secondary key is the sum
/// of temporal + speaker boost deltas, each in [0, boost_max]. Boosted score =
/// `base_score + boost_delta` where `base_score = 1.0 / (rank as f64 + RRF_K + 1)`.
/// Re-sort is stable: equal boosted scores preserve input order.
///
/// - `drawers`: ranked list from the shaped recall, in evidence-first order.
/// - `filter`: the caller's filter. The temporal window is read from it.
/// - `query`: the raw query string, used for self-reference detection.
/// - `limit`: result cap.
///
/// Returns up to `limit` (drawer, score) pairs in boosted rank order.
pub fn boost(
    drawers: Vec<Drawer>,
    filter: &Filter,
    query: &str,
    limit: usize,
) -> Vec<(Drawer, f64)> {
    if drawers.is_empty() {
        return Vec::new();
    }

    // Extract temporal window from the filter chain. None means inactive.
    let temporal_window = extract_temporal_window(filter);

    // Detect self-reference in the query. False means inactive.
    let apply_speaker = is_self_reference_query(query);

    // Build (drawer, boosted_score) pairs.
    let mut scored: Vec<(Drawer, f64)> = drawers
        .into_iter()
        .enumerate()
        .map(|(rank, drawer)| {
            let base_score = 1.0 / (rank as f64 + RRF_K + 1.0);

            // Temporal boost: full boost if inside window, zero otherwise.
            // Active only when the filter chain contained temporal bounds.
            let mut delta = 0.0;
            if let Some((start, end)) = temporal_window {
                if is_inside_window(drawer.event_time, start, end) {
                    delta += TEMPORAL_BOOST_MAX;
                }
            }

            // Speaker-aware boost: boost MCP-agent-authored drawers when the
            // query references the assistant's prior statements.
            // Channel::McpAgent is stamped at capture time for MCP server rows
            // (bits 6–11 of the provenance bitmap per provenance.rs).
            if apply_speaker && drawer.channel() == Channel::McpAgent {
                delta += SPEAKER_BOOST_MAX;
            }

            (drawer, base_score + delta)
        })
        .collect();

    // Stable sort by boosted score, descending. Equal scores keep input order.
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    scored.truncate(limit);
    scored
}

// MARK: - Helpers

/// Returns true when `date_ms` falls within the half-open session window [start, end).
///
/// - `start == None`: no lower bound (open from the beginning of time).
/// - `end == None`: no upper bound (open to the future).
///
/// Boundary semantics: >= start (inclusive), < end (exclusive).
fn is_inside_window(date_ms: i64, start: Option<i64>, end: Option<i64>) -> bool {
    if let Some(s) = start {
        if date_ms < s {
            return false;
        }
    }
    if let Some(e) = end {
        if date_ms >= e {
            return false;
        }
    }
    true
}
