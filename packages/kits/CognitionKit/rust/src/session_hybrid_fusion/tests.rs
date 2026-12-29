// codechi:test rit
//! Over 150 lines: tests only; the small-files rule starts a new test file past 300 lines.
use super::*;
use super::support::{make_drawer, NOW_MS};
use locus_kit::provenance::Channel;
use locus_kit::filter::Filter;

// SHF-10: a pathological query leaves the cue terms bounded at CUE_TERMS_CAP.
// Without the cap, a long query feeds an O(terms × pool) rerank loop, a DoS
// surface via moot_recall_shaped.
#[test]
fn shf10_pathological_query_capped_at_bound() {
    // Build a query with 2× the cap in whitespace-separated tokens.
    let token_count = CUE_TERMS_CAP * 2; // 400 tokens
    let long_query: String = (0..token_count)
        .map(|i| format!("token{i}"))
        .collect::<Vec<_>>()
        .join(" ");

    let terms = query_to_cue_terms(&long_query);

    assert_eq!(
        terms.len(),
        CUE_TERMS_CAP,
        "cue terms must be bounded at CUE_TERMS_CAP regardless of query length"
    );
}

// SHF-11: normal query — cue terms count is below cap (no truncation applied).
#[test]
fn shf11_normal_query_below_cap_passes_through() {
    let query = "what did you say about quantum mechanics in our last session";
    let terms = query_to_cue_terms(query);

    // 11 whitespace-separated non-empty tokens: what/did/you/say/about/
    // quantum/mechanics/in/our/last/session — all under the cap.
    assert_eq!(terms.len(), 11,
        "normal query: all tokens pass through unchanged (no cap applied)");
}

// SHF-12: query_to_cue_terms is deterministic; a normal query produces
// byte-identical output across two calls.
#[test]
fn shf12_cue_terms_deterministic_for_normal_query() {
    let query = "five token normal query test";

    let terms1 = query_to_cue_terms(query);
    let terms2 = query_to_cue_terms(query);

    assert_eq!(terms1, terms2,
        "query_to_cue_terms must be deterministic");
    assert_eq!(
        terms1,
        vec!["five", "token", "normal", "query", "test"],
        "query_to_cue_terms must match raw whitespace split for a query below the cap"
    );
}

// SHF-1: temporal window extraction returns None when no temporal bounds.
#[test]
fn shf1_no_temporal_bounds_returns_none() {
    assert!(extract_temporal_window(&Filter::CurrentlyBelieve).is_none());
    assert!(extract_temporal_window(&Filter::Unconfirmed).is_none());
    assert!(extract_temporal_window(&Filter::All(vec![Filter::CurrentlyBelieve])).is_none());
}

// SHF-2: temporal window extracted from CreatedAfter / CreatedBefore.
#[test]
fn shf2_temporal_bounds_extracted() {
    let filter = Filter::All(vec![
        Filter::CreatedAfter(NOW_MS - 7_200_000),
        Filter::CreatedBefore(NOW_MS - 600_000),
    ]);
    let window = extract_temporal_window(&filter).unwrap();
    assert_eq!(window.0, Some(NOW_MS - 7_200_000));
    assert_eq!(window.1, Some(NOW_MS - 600_000));
}

// SHF-3: self-reference query detection — positive cases.
#[test]
fn shf3_self_reference_patterns_detected() {
    assert!(is_self_reference_query("what did you say about that"));
    assert!(is_self_reference_query("you mentioned the deadline"));
    assert!(is_self_reference_query("your earlier response was correct"));
    assert!(is_self_reference_query("as you said, the answer is"));
}

// SHF-4: self-reference query detection — negative cases.
#[test]
fn shf4_non_self_reference_not_detected() {
    assert!(!is_self_reference_query("what is quantum entanglement"));
    assert!(!is_self_reference_query("find sessions about databases"));
    assert!(!is_self_reference_query("recent notes on Swift concurrency"));
}

// SHF-5: temporal boost lifts in-window drawer above out-of-window drawer.
#[test]
fn shf5_temporal_boost_reorders_near_equal_drawers() {
    let window_start = NOW_MS - 7_200_000;
    let window_end = NOW_MS - 600_000;

    // Out-of-window at rank 0 (ranked first by the recall).
    let out = make_drawer("out-window", NOW_MS - 86_400_000, 0);
    // In-window at rank 1.
    let in_win = make_drawer("in-window", NOW_MS - 3_600_000, 0);

    let filter = Filter::All(vec![
        Filter::CreatedAfter(window_start),
        Filter::CreatedBefore(window_end),
    ]);
    let result = boost(vec![out, in_win], &filter, "session topic", 10);

    assert_eq!(result.len(), 2);
    assert_eq!(result[0].0.id, "in-window",
        "temporal boost must lift in-window drawer above out-of-window drawer");
}

// SHF-6: speaker boost lifts McpAgent drawer for self-reference query.
#[test]
fn shf6_speaker_boost_lifts_mcp_agent_drawer() {
    // McpAgent channel: rawValue 2, bits 6–11 → provenance = 2 << 6 = 128.
    let mcp_provenance = Channel::McpAgent.raw_value() << 6;

    // User-authored at rank 0, MCP-authored at rank 1.
    let user = make_drawer("user-authored", NOW_MS, 0);
    let mcp = make_drawer("mcp-authored", NOW_MS, mcp_provenance);

    let result = boost(
        vec![user, mcp],
        &Filter::Unconfirmed,
        "what did you say about the deployment",
        10,
    );

    assert_eq!(result[0].0.id, "mcp-authored",
        "speaker boost must lift AI-authored drawer for self-reference query");
}

// SHF-7: evidence gate — max boost cannot displace a rank-0 hit when the
// frame-only hit is at rank >= 36 (invariant threshold, see module doc).
#[test]
fn shf7_evidence_gate_holds_at_rank_40() {
    let window_start = NOW_MS - 3_700_000;
    let window_end = NOW_MS + 3_700_000;
    let mcp_provenance = Channel::McpAgent.raw_value() << 6;

    // Rank 0: evidence-bearing, outside window, user-authored (no boost).
    let evidence = make_drawer("evidence-bearing", NOW_MS - 7_200_000, 0);

    // Ranks 1–39: filler hits, all outside window, user-authored (no boost).
    let mut all_drawers = vec![evidence];
    for i in 1..=39_i64 {
        // Offset starts at (i+12)*600s ago → all > 7800s ago, outside window.
        let offset_ms = (i + 12) * 600_000;
        all_drawers.push(make_drawer("filler", NOW_MS - offset_ms, 0));
    }

    // Rank 40: frame-only, inside window, mcpAgent (gets max boost 0.006).
    // At rank 40: base = 1/101 ≈ 0.0099. Boosted = 0.0099 + 0.006 = 0.0159.
    // evidenceHit at rank 0: base = 1/61 ≈ 0.0164. 0.0164 > 0.0159 ✓
    all_drawers.push(make_drawer("frame-only", NOW_MS, mcp_provenance));

    let filter = Filter::All(vec![
        Filter::CreatedAfter(window_start),
        Filter::CreatedBefore(window_end),
    ]);
    let result = boost(
        all_drawers,
        &filter,
        "what did you say about quantum mechanics",
        50,
    );

    assert_eq!(result[0].0.id, "evidence-bearing",
        "evidence gate: rank-0 evidence hit must not be displaced by boosted rank-40 frame-only hit");
}

// SHF-8: no boosts — output preserves input order unchanged.
#[test]
fn shf8_no_boosts_preserves_order() {
    let drawers = (0..4_i64).map(|i| {
        make_drawer(&format!("d-{i}"), NOW_MS - i * 300_000, 0)
    }).collect::<Vec<_>>();

    // No temporal bounds, no self-reference query.
    let result = boost(drawers, &Filter::Unconfirmed, "find items", 10);

    let ids: Vec<String> = result.into_iter().map(|(d, _)| d.id).collect();
    assert_eq!(ids, vec!["d-0", "d-1", "d-2", "d-3"],
        "no boosts active — SessionHybridFusion must return input order unchanged");
}

// SHF-9: determinism — identical inputs produce identical order across two calls.
#[test]
fn shf9_deterministic_ranking() {
    let window_start = NOW_MS - 7_200_000;
    let make_drawers = || {
        (0..5_i64).map(|i| {
            make_drawer(&format!("d-{i}"), NOW_MS - i * 600_000, 0)
        }).collect::<Vec<_>>()
    };
    let filter = Filter::CreatedAfter(window_start);
    let query = "you mentioned content";

    let ids1: Vec<_> = boost(make_drawers(), &filter, query, 5)
        .into_iter().map(|(d, _)| d.id).collect();
    let ids2: Vec<_> = boost(make_drawers(), &filter, query, 5)
        .into_iter().map(|(d, _)| d.id).collect();
    assert_eq!(ids1, ids2, "SessionHybridFusion must produce identical ranking for identical inputs");
}
