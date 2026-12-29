use super::*;
use locus_kit_schema_migrations::LocusKitSchemaUpgradeError;

pub(super) fn fact_source_regrade_repair_in(
    storage: &dyn persistence_kit::Storage,
    admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission,
    now_ms: i64,
) -> Result<(), LocusKitSchemaUpgradeError> {
    let result = (|| {
        let repaired = locus_kit_schema_migrations::repair_locus_kit_access_fields(storage, Some(admission), now_ms)?;
        let refreshed = locus_kit::drawer_fingerprint_refresh::backfill(storage).map_err(LocusKitSchemaUpgradeError::LocusKit)?;
        let demoted = locus_kit::fact_source_regrade::backfill_accepted(storage, now_ms).map_err(LocusKitSchemaUpgradeError::LocusKit)?;
        let regraded = locus_kit::fact_source_regrade::backfill_lax(storage, now_ms).map_err(LocusKitSchemaUpgradeError::LocusKit)?;
        Ok::<_, LocusKitSchemaUpgradeError>((repaired, refreshed, demoted, regraded))
    })();
    let closed = storage.close().map_err(LocusKitSchemaUpgradeError::from);
    let result = result.and_then(|report| closed.map(|()| report));
    match result {
        Ok((repaired, refreshed, demoted, regraded)) => {
            for line in access_field_repair_lines(&repaired) {
                println!("{line}");
            }
            println!("{}", fingerprint_refresh_line(refreshed));
            if demoted == 0 {
                println!("  ✓ accepted facts: none laxer than their source");
            } else {
                println!("  ✓ accepted-fact re-grade: {demoted} accepted fact(s) contested, each under the stricter of its own access and its source's");
            }
            if regraded.regraded == 0 {
                println!("  ✓ active, pending and contested facts: none laxer than their source, no floor to record");
            } else {
                println!("  ✓ active-fact re-grade: {} fact(s) re-graded: each raised to the stricter of its own access and its source's, its filed-access floor recorded, or, where its source is empty or absent, its stored whole floor kept and marked",
                    regraded.regraded);
            }
            if regraded.fell_back > 0 {
                println!("  ✓ filed-access floors: {} fact(s) read against their source's access today: its audit trail does not give its access at the fact's filing",
                    regraded.fell_back);
            }
            if regraded.trail_cleared > 0 {
                println!("  ✓ trail-cleared floors: {} field(s) on {} fact(s) cleared by their source's audit trail at the fact's filing: each event reason names them",
                    regraded.trail_cleared_fields, regraded.trail_cleared);
            }
            Ok(())
        }
        Err(error) => {
            println!("  ✗ fact source re-grade repair failed: {error}\n    Run `mootx01 upgrade` to retry.");
            Err(error)
        }
    }
}
