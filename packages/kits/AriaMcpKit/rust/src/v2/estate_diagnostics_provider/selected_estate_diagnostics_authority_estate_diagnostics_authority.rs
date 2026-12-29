//! Over 150 lines: the `EstateDiagnosticsAuthority` impl for
//! `SelectedEstateDiagnosticsAuthority` is one trait impl block whose
//! `snapshot` body alone is over 130 lines; it cannot be split without a logic
//! edit.
use crate::v2::estate_diagnostics::{
    DiagnosticsMemory, EstateDiagnosticsAuthority, EstateDiagnosticsContext, EstateDiagnosticsFailure,
    EstateDiagnosticsGrant, EstateDiagnosticsOperation, EstateDiagnosticsSnapshot, EstateRebuildState,
};
use genius_locus_kit_migrations::SharedContentMigrationExt;
use uuid::Uuid;

use super::SelectedEstateDiagnosticsAuthority;

impl EstateDiagnosticsAuthority for SelectedEstateDiagnosticsAuthority<'_> {
    fn authorize(
        &self,
        _operation: EstateDiagnosticsOperation,
        requested_estate_id: Option<Uuid>,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateDiagnosticsGrant, EstateDiagnosticsFailure> {
        self.validate_context(context)?;
        if requested_estate_id.is_some_and(|estate_id| estate_id != self.estate_id()) {
            return Err(EstateDiagnosticsFailure::operational(
                "estate_unavailable",
                "The requested estate is not available to this caller.",
                false,
            ));
        }
        Ok(self.grant())
    }

    fn snapshot(
        &self,
        operation: EstateDiagnosticsOperation,
        grant: &EstateDiagnosticsGrant,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateDiagnosticsSnapshot, EstateDiagnosticsFailure> {
        self.validate_context(context)?;
        if grant != &self.grant() {
            return Err(EstateDiagnosticsFailure::operational(
                "estate_unavailable",
                "The selected estate changed during diagnostics.",
                true,
            ));
        }
        let coord = self.registry.default.coord.lock().map_err(|_| {
            EstateDiagnosticsFailure::operational("estate_unavailable", "The selected estate is unavailable.", true)
        })?;
        let handle = &self.registry.default.handle;
        let mounted = matches!(
            coord.mount_state(handle),
            Some(genius_locus_kit::EstateMountState::Mounted)
        );
        let mut snapshot = self.base_snapshot(mounted);
        match operation {
            // Liveness stays lightweight: one COUNT over drawers, read for the
            // LSA retrain backstop declaration; no inventory, fact, drain,
            // rebuild, or audit read in this arm.
            EstateDiagnosticsOperation::Ping => {
                snapshot.drawer_rows = coord.count_drawer_rows(handle).ok().map(|n| n as u64);
            }
            EstateDiagnosticsOperation::Status => {
                // Every count is a COUNT query in the store (LocusKit
                // `count_status_drawers` / `count_status_kg_facts`): the
                // untombstoned, bulk-exportable drawers in Cluster A, the
                // subject debt over the same visible drawers with content,
                // and every active fact that passes derivation acceptance, provisional
                // or accepted.
                // No drawer row is loaded.
                let drawers = coord
                    .count_status_drawers(handle)
                    .map_err(|error| Self::map_error("estate status", error))?;
                snapshot.memory_count = drawers.active as u64;
                snapshot.subjects_eligible = drawers.subject_eligible as u64;
                snapshot.subjects_bearing = drawers.subject_bearing as u64;
                snapshot.fact_count = coord
                    .count_status_kg_facts(handle)
                    .map_err(|error| Self::map_error("estate status", error))?
                    .active as u64;
                // The floor reads as 0 when unset, as the extraction duty reads it.
                snapshot.fact_confidence_floor = coord
                    .provisioned_fact_confidence_floor(handle)
                    .map_err(|error| Self::map_error("estate status", error))?;
                // Best-effort, all three: a diagnostics read must not fail
                // because one field could not be gathered.
                snapshot.recall_trace_count =
                    coord.count_recall_traces(handle).ok().map(|count| count as u64);
                snapshot.sync_state = coord
                    .sync_state_token(handle)
                    .ok()
                    .unwrap_or_else(|| "local-only".to_owned());
                snapshot.shared_content_migration = Self::shared_content_migration(
                    coord.shared_content_reclaim_status(handle),
                );
                snapshot.encoders = coord.encoder_placements(handle).into_iter().map(Into::into).collect();
                // The process's fact-chain loads (worker children's included): process-wide, not per estate.
                snapshot.fact_models = model_runtime_kit::ModelPlacements::shared().all().into_iter().map(Into::into).collect();
                snapshot.drains = Self::drains(&coord, handle, context.clock_millis)?;
                // Read the FDC floor from the estate meta table. The coord
                // lock is already held; go through the store directly to
                // avoid a double-lock. None means the key has never been set.
                snapshot.fdc_floor = self.registry.default.store
                    .get_meta(crate::interface_tools::FDC_RECALCED_DATA_VERSION_META_KEY)
                    .ok()
                    .flatten();
            }
            EstateDiagnosticsOperation::Map => {
                let drawers = coord
                    .all_drawers(handle)
                    .map_err(|error| Self::map_error("estate map", error))?;
                let node_ids: Vec<_> = drawers.iter().map(|drawer| drawer.parent_node_id.clone()).collect();
                let names = coord
                    .try_resolve_drawer_node_names(handle, &node_ids)
                    .map_err(|error| {
                        // Fixed refusal; the cause goes to stderr only (ARIA_MCP_SPEC.md § 6.1).
                        eprintln!("estate map placement lookup failed: {error:?}");
                        EstateDiagnosticsFailure::operational(
                            "estate_unavailable",
                            "The selected estate could not complete estate map.".to_owned(),
                            true,
                        )
                    })?;
                snapshot.memories = drawers
                    .into_iter()
                    .filter(|drawer| drawer.tombstoned_at.is_none())
                    .map(|drawer| {
                        let (wing, room) = names.get(&drawer.parent_node_id).cloned().unwrap_or_default();
                        DiagnosticsMemory {
                            wing,
                            room,
                            lifecycle: Self::lifecycle(drawer.state().is_cluster_a()),
                            bulk_exportable: drawer.adjective_sensitivity().is_bulk_exportable(),
                        }
                    })
                    .collect();
            }
            EstateDiagnosticsOperation::Drain => { snapshot.drains = Self::drains(&coord, handle, context.clock_millis)?; }
            EstateDiagnosticsOperation::Rebuild => {
                snapshot.last_maintenance = coord.estate_for(handle).ok()
                    .and_then(|estate| estate.meta(crate::v2::data_mobility::MAINTENANCE_META_KEY).ok().flatten())
                    .and_then(|json| serde_json::from_str::<crate::v2::data_mobility::V2MaintenanceReport>(&json).ok())
                    .and_then(|report| serde_json::to_value(report).ok());
                let matrix = coord.matrix_refresh_status(handle).map_err(|_| EstateDiagnosticsFailure::operational(
                    "matrix_status_unavailable", "Matrix refresh status is unavailable.", true))?;
                snapshot.rebuild = if coord.derived_rebuild_active(handle) || matrix.phase == "running" || matrix.phase == "queued" {
                    EstateRebuildState::Running
                } else {
                    EstateRebuildState::Idle
                };
                snapshot.rebuild_progress = coord.derived_rebuild_progress(handle).map(|p| serde_json::json!({
                    "phase": p.phase.as_str(), "model_id": p.model_id, "done": p.done, "total": p.total
                }));
                let h = matrix.watermark;
                snapshot.matrix = Some(serde_json::json!({
                    "phase":matrix.phase, "generation":matrix.generation,
                    "watermark":format!("{}.{}.{}",h.physical_time,h.logical_count,h.node_id),
                    "reason":matrix.reason, "migration_phase":matrix.migration_phase,
                    "reclaimed_bytes":matrix.reclaimed_bytes
                }));
            }
            EstateDiagnosticsOperation::Timing => { snapshot.timing = Self::timing(&coord, handle)?; }
        }
        Ok(snapshot)
    }

    fn revalidate(
        &self,
        _operation: EstateDiagnosticsOperation,
        grant: &EstateDiagnosticsGrant,
        context: &EstateDiagnosticsContext,
    ) -> Result<(), EstateDiagnosticsFailure> {
        self.validate_context(context)?;
        if grant != &self.grant() {
            return Err(EstateDiagnosticsFailure::operational(
                "estate_unavailable",
                "The selected estate changed during diagnostics.",
                true,
            ));
        }
        Ok(())
    }
}
