// codechi:test zit
//! Decline history order and membership.
//! `HistoryCalls` and its two statics record only this file's policy calls, so they stay here, not in support.rs.

use std::sync::Mutex;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;
use super::support::{NOW, WITHDRAWN_RAW, PROPOSED_RAW, stored_label, BACKENDS, open, request_for, Edge, seed, forward, describe};

/// Each filing a recorder sees appends one history vector. Each recorder has its own
/// buffer, so tests that run in parallel do not share one.
type HistoryCalls = Mutex<Vec<Vec<(Option<u8>, String)>>>;
static ORDER_CALLS: HistoryCalls = Mutex::new(Vec::new());
static EXCLUDE_CALLS: HistoryCalls = Mutex::new(Vec::new());

fn record_order(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    ORDER_CALLS.lock().unwrap().push(history.to_vec());
    false
}

fn record_exclude(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    EXCLUDE_CALLS.lock().unwrap().push(history.to_vec());
    false
}

/// Decline history is ordered by filed_at ascending, then by the id's UTF-8 bytes. The
/// rows are inserted out of that order, so storage order cannot satisfy the test. The
/// full history of a pair with reversed, upper-case, undeclared and tombstoned rows is
/// asserted too: each row's tier, `None` for an unknown prefix, and the order.
#[test]
fn history_order_is_filed_at_then_id_bytes() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let t1 = NOW + 1;
        let t5 = NOW + 5;
        seed(&fixture, Edge { filed_at: t5, ..Edge::contradiction("b-row", "b-label", WITHDRAWN_RAW, forward(&fixture)) });
        seed(&fixture, Edge { filed_at: t5, ..Edge::contradiction("a-row", "a-label", WITHDRAWN_RAW, forward(&fixture)) });
        seed(&fixture, Edge { filed_at: t1, ..Edge::contradiction("z-row", "z-label", WITHDRAWN_RAW, forward(&fixture)) });
        ORDER_CALLS.lock().unwrap().clear();
        let mut candidate = request_for(&fixture, "evidence-1");
        candidate.decline_suppresses = record_order;
        fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 40).unwrap();
        let labels: Vec<String> = ORDER_CALLS.lock().unwrap().first().cloned().unwrap_or_default().into_iter().map(|(_, l)| l).collect();
        if labels != ["z-label", "a-label", "b-label"] {
            failures.push(format!("{backend:?}: filed_at ascending, then id bytes ascending, got {labels:?}"));
        }

        let fixture = open(backend);
        let ends = forward(&fixture);
        let reverse_upper = (fixture.target.id.to_uppercase(), fixture.source.id.to_uppercase());
        let alpha = stored_label("tier2:alpha", "aria-v2:older");
        let edges = [
            Edge { filed_at: NOW + 1, ..Edge::contradiction("tun-e6", "tier3: epsilon", 7, ends.clone()) },
            Edge { filed_at: NOW + 5, tombstoned: Some(NOW + 4), ..Edge::contradiction("tun-e4", "tier3: gamma", WITHDRAWN_RAW, ends.clone()) },
            Edge { filed_at: NOW + 10, ..Edge::contradiction("tun-b", "dcp: beta", WITHDRAWN_RAW, ends.clone()) },
            Edge { filed_at: NOW + 10, ..Edge::contradiction("tun-c", "observed foreign label", 4, reverse_upper) },
            Edge { filed_at: NOW + 20, ..Edge::contradiction("tun-d", &alpha, 2, ends.clone()) },
            Edge { filed_at: NOW + 30, ..Edge::contradiction("tun-f", "tier2: delta", 5, (fixture.source.id.to_lowercase(), fixture.target.id.to_lowercase())) },
        ];
        for edge in edges {
            seed(&fixture, edge);
        }
        ORDER_CALLS.lock().unwrap().clear();
        let mut candidate = request_for(&fixture, "evidence-1");
        candidate.decline_suppresses = record_order;
        let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 40).unwrap();
        if describe(&outcome) != "created" {
            failures.push(format!("{backend:?}: the policy declines to suppress, so the filing creates, got {}", describe(&outcome)));
        }
        let expected = vec![
            (Some(3), "tier3: epsilon".to_owned()),
            (Some(3), "tier3: gamma".to_owned()),
            (Some(1), "dcp: beta".to_owned()),
            (None, "observed foreign label".to_owned()),
            (Some(2), alpha),
            (Some(2), "tier2: delta".to_owned()),
        ];
        let received = ORDER_CALLS.lock().unwrap().first().cloned().unwrap_or_default();
        if received != expected {
            failures.push(format!("{backend:?}: decline history mismatch\n  expected {expected:?}\n  received {received:?}"));
        }
    }
    assert!(failures.is_empty(), "history order mismatches:\n{}", failures.join("\n"));
}

/// Live rows never enter decline history, while tombstoned withdrawn and undeclared-raw
/// rows do. A tombstoned proposed row is not live, so it is history only if withdrawn.
/// A contradiction-kind edge on another pair, or a non-contradiction kind on this pair,
/// is excluded.
#[test]
fn history_excludes_live_rows_and_keeps_tombstoned_declines() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let forward = forward(&fixture);
        let other_pair = (fixture.source.id.clone(), Uuid::new_v4().to_string());
        seed(&fixture, Edge { tombstoned: Some(NOW + 2), ..Edge::contradiction("tun-live", "tombstoned live", PROPOSED_RAW, forward.clone()) });
        seed(&fixture, Edge::contradiction("tun-withdrawn", "withdrawn row", WITHDRAWN_RAW, forward.clone()));
        seed(&fixture, Edge { tombstoned: Some(NOW + 2), ..Edge::contradiction("tun-tombstoned", "tombstoned withdrawn", WITHDRAWN_RAW, forward.clone()) });
        seed(&fixture, Edge::contradiction("tun-raw5", "undeclared raw five", 5, forward.clone()));
        seed(&fixture, Edge { kind: TunnelKind::References, ..Edge::contradiction("tun-refs", "tier2: not a contradiction", WITHDRAWN_RAW, forward.clone()) });
        seed(&fixture, Edge::contradiction("tun-other", "tier2: another pair", WITHDRAWN_RAW, other_pair));

        EXCLUDE_CALLS.lock().unwrap().clear();
        let mut candidate = request_for(&fixture, "evidence-1");
        candidate.decline_suppresses = record_exclude;
        let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 40).unwrap();
        if describe(&outcome) != "created" {
            failures.push(format!("{backend:?}: the tombstoned live row is not live, so the pair files, got {}", describe(&outcome)));
        }
        let mut labels: Vec<String> = EXCLUDE_CALLS.lock().unwrap().first().cloned().unwrap_or_default().into_iter().map(|(_, l)| l).collect();
        labels.sort();
        let mut expected = vec!["tombstoned withdrawn".to_owned(), "undeclared raw five".to_owned(), "withdrawn row".to_owned()];
        expected.sort();
        if labels != expected {
            failures.push(format!("{backend:?}: decline history is the withdrawn, superseded and undeclared rows, got {labels:?}"));
        }
    }
    assert!(failures.is_empty(), "history membership mismatches:\n{}", failures.join("\n"));
}
