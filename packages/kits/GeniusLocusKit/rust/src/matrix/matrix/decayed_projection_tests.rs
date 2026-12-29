// codechi:test rit
// matrix/matrix/decayed_projection_tests.rs — pins the decayed O and T
// projections at one half-life.

use super::*;
use crate::audit::{AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};
use substrate_types::hlc::HLC;

fn capture(row: u8, field: &str, value: UnifiedAuditValue, ms: i64) -> UnifiedAuditEntry {
    // Route through new() so the content id is computed — add() rejects
    // entries whose id does not match (ingress gate).
    UnifiedAuditEntry::new(
        AuditTier::Locus,
        HLC { physical_time: ms, logical_count: 0, node_id: 0 },
        UnifiedAuditVerb::Capture,
        EntryUUID([row; 16]),
        field.to_string(),
        UnifiedAuditValue::Null,
        value,
        None,
    )
}

#[test]
fn decayed_co_occurrence_half_life_pin() {
    let mut log = UnifiedAuditLog::new();
    log.add(capture(1, "bm.x", UnifiedAuditValue::Bitmap(1), 0));
    log.add(capture(1, "bm.y", UnifiedAuditValue::Bitmap(2), 0));
    let now_ms: i64 = 60 * 86_400 * 1000;
    let projection = MatrixTier::decayed_co_occurrence(&log, now_ms);
    assert_eq!(projection.len(), 1);
    let key = MatrixCoOccurKey::new(
        MatrixValueCoord::new("bm.x".to_string(), UnifiedAuditValue::Bitmap(1)),
        MatrixValueCoord::new("bm.y".to_string(), UnifiedAuditValue::Bitmap(2)),
    );
    let w = projection.get(&key).copied().unwrap();
    assert!((w - 0.5).abs() < 1e-12);
}

#[test]
fn decayed_temporal_pin() {
    let mut log = UnifiedAuditLog::new();
    log.add(capture(0xA, "bm.x", UnifiedAuditValue::Bitmap(1), 0));
    log.add(capture(0xB, "bm.x", UnifiedAuditValue::Bitmap(2), 600_000));
    let now_ms: i64 = 600_000 + 30 * 86_400 * 1000;
    let tier = MatrixTier::rebuild_temporal_from_with_decay(
        &log, HLC::ZERO, &std::collections::HashMap::new(), Some(now_ms));
    assert_eq!(tier.decayed_as_of_ms, now_ms);
    assert_eq!(tier.temporal_causality_decayed.len(), 1);
    let w = tier.temporal_causality_decayed.values().next().copied().unwrap();
    assert!((w - 0.5).abs() < 1e-12);
    let plain = MatrixTier::rebuild_temporal(&log);
    assert!(plain.temporal_causality_decayed.is_empty() && plain.decayed_as_of_ms == 0);
}
