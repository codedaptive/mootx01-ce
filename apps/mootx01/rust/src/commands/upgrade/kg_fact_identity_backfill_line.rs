use locus_kit_schema_migrations::KGFactIdentityBackfillReport;

pub(super) fn kg_fact_identity_backfill_line(report: &KGFactIdentityBackfillReport) -> String {
    if report.scanned == 0 {
        return "  ✓ kg_facts identity columns: nothing to backfill".to_string();
    }
    format!(
        "  ✓ kg_facts identity backfill: {} scanned — addedBy {}, foreignSourceKey {}, foreignRecordID {}, local anchors kept {} (sensitivity inherited {}), unclassified {}",
        report.scanned,
        report.host_identities,
        report.foreign_palace_keys,
        report.triple_ids,
        report.local_drawer_ids,
        report.inheritance_applied,
        report.unclassified
    )
}

#[cfg(test)]
#[path = "kg_fact_identity_backfill_line_tests.rs"]
mod tests;
