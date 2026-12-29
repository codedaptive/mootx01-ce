// codechi:test rit
//! The store the producer registers: the faithful-wrapper proof, Bradley-Terry
//! structure, outcome shaping and the empty-estate store.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::recall::PreferenceStore;
use locus_kit::recall_trace_item::RecallTraceItem;
use neuron_kit::preference_producer::{preference_outcomes, PreferenceRecord};

use super::support::{capture, mark_used, produced_store, recall_writing_traces, NOW, NOW_ISO};

// ── Faithful wrapper (the conformance proof) ────────────────────────────────────

/// The producer's store MUST equal a direct neuron_kit::learned_preference call
/// on the producer's own records — bit-identical f32. Proves the producer is a
/// faithful cadence wrapper of the gated Bradley-Terry fitter and reinvents no
/// math.
#[test]
fn producer_equals_direct_learned_preference() {
    let registry = EstateRegistry::new_inmemory();
    let picked = capture(&registry, "picked memory");
    let _ = capture(&registry, "passed over one");
    let _ = capture(&registry, "passed over two");
    recall_writing_traces(&registry, 50);
    mark_used(&registry, &picked);

    let (store, records) = produced_store(&registry);
    assert!(!records.is_empty(), "trace history must yield curation records");

    // Direct oracle call on the producer's records.
    let tuples: Vec<(String, i64, i64)> = records
        .iter()
        .map(|r| (r.label.clone(), r.endorsements, r.dismissals))
        .collect();
    let strengths = neuron_kit::learned_preference(&tuples, NOW as f64 / 1_000.0).expect("direct learned_preference");
    let mut expected = std::collections::HashMap::new();
    for s in strengths {
        expected.insert(s.label, s.strength as f32);
    }

    for record in &records {
        let exp = expected.get(&record.label).copied().unwrap_or(0.0);
        assert_eq!(
            store.preference_score(&record.label),
            exp,
            "stored strength for {} must equal the direct learned_preference strength",
            record.label
        );
    }
}

// ── Structure sanity ────────────────────────────────────────────────────────────

/// A drawer surfaced AND used (endorsed) outranks a drawer surfaced and passed
/// over (dismissed) — the Bradley-Terry behaviour the fitter guarantees,
/// surfaced through the producer.
#[test]
fn endorsed_outscores_dismissed() {
    let registry = EstateRegistry::new_inmemory();
    let endorsed = capture(&registry, "the drawer the user picks");
    let dismissed = capture(&registry, "the drawer the user ignores");
    recall_writing_traces(&registry, 50);
    mark_used(&registry, &endorsed);

    let (store, _) = produced_store(&registry);
    assert!(
        store.preference_score(&endorsed) > store.preference_score(&dismissed),
        "the endorsed drawer must carry a higher preference strength than the dismissed one"
    );
}

// ── Outcome shaping ─────────────────────────────────────────────────────────────

/// preference_outcomes maps surfaced+used → endorsement and surfaced+passed →
/// dismissal, one record per distinct target, sorted ascending by label. The
/// implicit relevance signal: what the user picked vs ignored.
#[test]
fn outcome_shaping_counts_correctly() {
    let traces = vec![
        RecallTraceItem::new("t1", "A", NOW_ISO, None, RecallTraceItem::FLAG_USED),
        RecallTraceItem::new("t2", "A", NOW_ISO, None, RecallTraceItem::FLAG_USED),
        RecallTraceItem::new("t3", "A", NOW_ISO, None, 0),
        RecallTraceItem::new("t4", "B", NOW_ISO, None, 0),
    ];
    let records = preference_outcomes(&traces);
    assert_eq!(
        records,
        vec![
            PreferenceRecord { label: "A".into(), endorsements: 2, dismissals: 1 },
            PreferenceRecord { label: "B".into(), endorsements: 0, dismissals: 1 },
        ]
    );
}

// ── Totality ───────────────────────────────────────────────────────────────

/// An estate with no recall traces yields an empty store; every score is 0.0.
#[test]
fn empty_trace_estate_registers_zero_store() {
    let registry = EstateRegistry::new_inmemory();
    let (store, records) = produced_store(&registry);
    assert!(records.is_empty());
    assert_eq!(store.preference_score("nonexistent"), 0.0);
    assert_eq!(store.count(), 0);
}
