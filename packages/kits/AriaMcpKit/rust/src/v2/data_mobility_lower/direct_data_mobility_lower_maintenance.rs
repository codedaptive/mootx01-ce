//! `impl DirectDataMobilityLower`: the maintenance sources, the import tail and
//! its receipt, with the import tail's lanes.

use crate::estate_registry::OpenEstate;
use crate::v2::data_mobility::V2MaintenanceReport;

use super::DirectDataMobilityLower;

impl<'a> DirectDataMobilityLower<'a> {
    pub(super) fn maintenance_sources(&self, open: &OpenEstate) -> Result<Vec<locus_kit::drawer::Drawer>, String> {
        Ok(open.coord.lock().map_err(|_| "coordinator lock poisoned".to_owned())?
            .all_drawers(&open.handle).map_err(|error| format!("all_drawers: {error:?}"))?
            .into_iter().filter(|drawer| drawer.tombstoned_at.is_none() && drawer.is_currently_believed()
                && drawer.adjective_sensitivity().raw_value() <= self.maximum_sensitivity.raw_value()).collect())
    }

    /// The derived-signal tail of an import. It runs after the caller's rows
    /// are durable, so it never fails the call: a tail that cannot run returns
    /// an incomplete receipt carrying the cause, every owed signal is listed
    /// with its cause, and each cause is written to stderr for the operator.
    pub(super) fn rebuild_import(&self, open: &OpenEstate, ids: Result<Vec<String>, String>, topics: &str, now: i64)
        -> V2MaintenanceReport {
        let rebuilt = ids.and_then(|ids| open.coord.lock().map_err(|_| "coordinator lock poisoned".to_string())?
            .rebuild_derived_signals(&open.handle, Some(&ids), None, &import_tail_lanes(),
                topics == "now", Some(genius_locus_kit::EstateCoordinator::IMPORT_TAIL_LEXICON_BUILD_LIMIT), now).map_err(|error| match error {
                    genius_locus_kit::signal_read::SignalReadError::Underlying(text) => text,
                    other => other.to_string(),
                }));
        let receipt = match rebuilt {
            Ok(report) => V2MaintenanceReport::from_rebuild(report, "import", "all", topics),
            Err(cause) => {
                eprintln!("[aria-mcp] import derived-signal tail did not run: {cause}");
                V2MaintenanceReport::failed("import", "all", topics, cause)
            }
        };
        for owed in &receipt.owed_signals {
            eprintln!("[aria-mcp] import derived signal owed: {} {} ({})", owed.lane, owed.scope_id, owed.reason);
        }
        self.record_maintenance(open, &receipt);
        receipt
    }

    pub(super) fn record_maintenance(&self, open: &OpenEstate, receipt: &V2MaintenanceReport) {
        if let Ok(json) = serde_json::to_string(receipt) {
            if let Ok(coordinator) = open.coord.lock() {
                if let Ok(estate) = coordinator.estate_for(&open.handle) {
                    let _ = estate.set_meta(crate::v2::data_mobility::MAINTENANCE_META_KEY, &json);
                }
            }
        }
    }
}

/// The derived lanes an import tail rebuilds: the wing lexicon always, the wing
/// LSA only while `WING_LSA_ENABLED` is on.
fn import_tail_lanes() -> Vec<String> {
    if genius_locus_kit::scoped_lsa::WING_LSA_ENABLED { vec!["lsa".into(), "lexicon".into()] } else { vec!["lexicon".into()] }
}
