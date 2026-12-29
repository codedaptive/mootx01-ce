// codechi:test rit
//! Audit recovery: batch, streaming and as-of rebuilds match the live
//! projection.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditProjectionFold, AuditRecovery, AuditTier, UnifiedAuditEntry, UnifiedAuditLog,
    UnifiedAuditValue, UnifiedAuditVerb,
};

use super::support::{entry, ROW_A, ROW_B};

#[test]
fn recovery_reproduces_live_projection() {
    let events = vec![
        entry(
            AuditTier::Locus,
            10,
            ROW_A,
            "f",
            UnifiedAuditValue::Integer(1),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Rag,
            15,
            ROW_B,
            "g",
            UnifiedAuditValue::Integer(2),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Locus,
            20,
            ROW_A,
            "f",
            UnifiedAuditValue::Integer(3),
            UnifiedAuditVerb::Mutate,
        ),
        entry(
            AuditTier::Rag,
            25,
            ROW_B,
            "g",
            UnifiedAuditValue::Integer(7),
            UnifiedAuditVerb::Mutate,
        ),
    ];
    let log = UnifiedAuditLog::with_entries(events);
    let live = AuditProjectionFold::project(&log);

    let result = AuditRecovery::rebuild(&log);
    assert_eq!(result.entries_replayed, 4);
    assert_eq!(result.rows_rebuilt, 2);
    assert_eq!(result.locus_rows, 1);
    assert_eq!(result.rag_rows, 1);
    assert_eq!(result.projection, live);

    let divergence = AuditRecovery::verify(&result.projection, &live);
    assert!(divergence.is_empty());
}

#[test]
fn streaming_replay_matches_batch() {
    let events = vec![
        entry(
            AuditTier::Locus,
            10,
            ROW_A,
            "f",
            UnifiedAuditValue::Integer(1),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Rag,
            20,
            ROW_B,
            "g",
            UnifiedAuditValue::Integer(2),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Locus,
            30,
            ROW_A,
            "f",
            UnifiedAuditValue::Integer(3),
            UnifiedAuditVerb::Mutate,
        ),
    ];
    let batch = AuditRecovery::rebuild(&UnifiedAuditLog::with_entries(events.clone()));
    let streamed = AuditRecovery::rebuild_streaming(events);
    assert_eq!(streamed.projection, batch.projection);
}

#[test]
fn recovery_as_of_reconstructs_historical_state() {
    let t10 = HLC::new(10, 0, 1);
    let t30 = HLC::new(30, 0, 1);
    let log = UnifiedAuditLog::with_entries([
        UnifiedAuditEntry::new(
            AuditTier::Locus,
            t10,
            UnifiedAuditVerb::Capture,
            ROW_A,
            "f",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Integer(1),
            None,
        ),
        UnifiedAuditEntry::new(
            AuditTier::Rag,
            t30,
            UnifiedAuditVerb::Capture,
            ROW_B,
            "g",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Integer(2),
            None,
        ),
    ]);
    let as_of_t20 = AuditRecovery::rebuild_as_of(&log, HLC::new(20, 0, 1));
    assert_eq!(as_of_t20.entries_replayed, 1);
    assert_eq!(as_of_t20.rows_rebuilt, 1);
    assert_eq!(as_of_t20.locus_rows, 1);
    assert_eq!(as_of_t20.rag_rows, 0);
}
