// codechi:test rit
// Timestamps: `updated_at` is the codec's whole-second text at the edge
// instants (K-279), and the Jev audit HLC is the same clamped millisecond.

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

use super::support::{audit_events, memory_table};

/// The codec's whole-second vectors (K-279): an epoch-millisecond instant, the
/// `updated_at` text the table stores for it, and the audit HLC millisecond a
/// Jev write records for it. `-12219292801000` is the last second before the
/// 1582 Gregorian reform day, in the proleptic Gregorian calendar the codec
/// writes; the last instant is past the year-9999 bound, so the codec clamps it
/// to that bound's final second, and its audit HLC to the bound's final
/// millisecond, `253402300799999`. The in-range instants map to themselves.
const UPDATED_AT_VECTORS: [(i64, &str, i64); 4] = [
    (-12_219_292_801_000, "1582-10-14T23:59:59Z", -12_219_292_801_000),
    (-62_135_596_800_000, "0001-01-01T00:00:00Z", -62_135_596_800_000),
    (253_402_300_799_000, "9999-12-31T23:59:59Z", 253_402_300_799_000),
    (253_402_300_800_000, "9999-12-31T23:59:59Z", 253_402_300_799_999),
];

/// The `updated_at` text of `key`'s row, read back raw from the table; `None`
/// when the row is absent.
fn updated_at_of(storage: &dyn Storage, key: &str) -> Option<String> {
    let predicate = StoragePredicate::Eq(Column::new(EstatePreferenceTable::TABLE_NAME, "key"), TypedValue::Text(key.into()));
    let rows = storage.row_store().query(EstatePreferenceTable::TABLE_NAME, Some(&predicate), &[], None, None).unwrap();
    match rows.first().and_then(|row| row.get("updated_at")) {
        Some(TypedValue::Text(value)) => Some(value.clone()),
        _ => None,
    }
}

/// Swift twin: `EstatePreferenceTableTests.updatedAtUsesTheCodecWholeSecondAtEdgeInstants`.
/// K-279; PERSISTENCEKIT_SPEC I-3 (dates are TEXT ISO-8601): the stamp is the
/// codec's whole-second text at each edge instant, the year-0001 floor and the
/// year-9999 ceiling (past it, clamped) included.
#[test]
fn updated_at_uses_the_codec_whole_second_at_edge_instants() {
    // The vectors' third field is the Jev audit HLC; a plain set writes no audit event.
    for (now_ms, expected, _) in UPDATED_AT_VECTORS {
        let (table, storage) = memory_table();
        table.set(EstatePreferenceRow::RecallEffort, "high", now_ms).unwrap();
        assert_eq!(
            updated_at_of(storage.as_ref(), EstatePreferenceRow::RecallEffort.as_str()).as_deref(),
            Some(expected),
            "now_ms {now_ms}"
        );
    }
}

/// Swift twin: `EstatePreferenceTableTests.jevUpdatedAtUsesTheCodecWholeSecondAtEdgeInstants`.
/// K-279; PERSISTENCEKIT_SPEC I-3 (dates are TEXT ISO-8601): the Jev switch
/// row is stamped by the same codec at the same edge instants, and the audit
/// event that write appends carries the same clamped millisecond as its HLC
/// physical time (one clamp, shared by the stamp and the HLC).
#[test]
fn jev_updated_at_uses_the_codec_whole_second_at_edge_instants() {
    for (now_ms, expected, audit_ms) in UPDATED_AT_VECTORS {
        let (table, storage) = memory_table();
        table.set_jev_judge(Some("on"), None, false, false, now_ms).unwrap();
        assert_eq!(
            updated_at_of(storage.as_ref(), EstatePreferenceRow::JevJudgeSwitch.as_str()).as_deref(),
            Some(expected),
            "now_ms {now_ms}"
        );
        let event = audit_events(&storage).into_iter()
            .rfind(|event| event.verb == EstatePreferenceTable::JEV_AUDIT_VERB)
            .expect("the Jev audit event");
        assert_eq!(event.hlc.physical_time, audit_ms, "now_ms {now_ms}: the audit HLC is the clamped millisecond");
    }
}
