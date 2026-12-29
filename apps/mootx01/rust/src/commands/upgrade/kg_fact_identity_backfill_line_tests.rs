use super::kg_fact_identity_backfill_line;
use locus_kit_schema_migrations::KGFactIdentityBackfillReport;

#[test]
fn the_identity_backfill_line_reports_each_count_or_nothing_to_backfill() {
    let rows = [
        (KGFactIdentityBackfillReport::default(), "  ✓ kg_facts identity columns: nothing to backfill"),
        (
            KGFactIdentityBackfillReport {
                scanned: 28,
                local_drawer_ids: 4,
                inheritance_applied: 3,
                host_identities: 7,
                foreign_palace_keys: 6,
                triple_ids: 9,
                unclassified: 2,
            },
            "  ✓ kg_facts identity backfill: 28 scanned — addedBy 7, foreignSourceKey 6, foreignRecordID 9, local anchors kept 4 (sensitivity inherited 3), unclassified 2",
        ),
    ];
    for (report, expected) in rows {
        assert_eq!(kg_fact_identity_backfill_line(&report), expected);
    }
}
