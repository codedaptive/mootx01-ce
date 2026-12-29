use crate::v2::estate_diagnostics::{
    DiagnosticsLifecycle, EstateDiagnosticsFailure, EstateDrain, EstateDrainState, SharedContentMigration,
};
use genius_locus_kit_migrations::SharedContentReclaimStatus;

use super::SelectedEstateDiagnosticsAuthority;

impl<'a> SelectedEstateDiagnosticsAuthority<'a> {
    pub(super) fn map_error(operation: &'static str, error: impl std::fmt::Debug) -> EstateDiagnosticsFailure {
        EstateDiagnosticsFailure::operational(
            "estate_unavailable",
            format!("The selected estate could not complete {operation}: {error:?}"),
            true,
        )
    }

    pub(super) fn drains(
        coord: &genius_locus_kit::EstateCoordinator,
        handle: &genius_locus_kit::EstateHandle,
        now_ms: i64,
    ) -> Result<Vec<EstateDrain>, EstateDiagnosticsFailure> {
        // GeniusLocusKit's report order, never re-sorted (Swift's typedDrains keeps it too).
        let drains: Vec<_> = coord
            .drain_statuses_at(handle, now_ms)
            .map_err(|error| Self::map_error("drain status", error))?
            .into_iter()
            .map(|status| {
                let state = if status.is_draining() { EstateDrainState::Draining } else { EstateDrainState::Idle };
                EstateDrain {
                    name: status.name, state, pending: status.pending as u64,
                    detail: status.detail, rejected: status.rejected.map(|n| n as u64),
                }
            })
            .collect();
        Ok(drains)
    }

    pub(super) fn lifecycle(active: bool) -> DiagnosticsLifecycle {
        if active { DiagnosticsLifecycle::CurrentClusterA } else { DiagnosticsLifecycle::Other }
    }

    pub(super) fn shared_content_migration(
        status: SharedContentReclaimStatus,
    ) -> Option<SharedContentMigration> {
        let state = serde_json::to_value(status.state?).ok()?.as_str()?.to_owned();
        Some(SharedContentMigration {
            state,
            estimated_reclaimable_bytes: status
                .estimated_reclaimable_bytes
                .and_then(|value| value.try_into().ok()),
            reclaimed_bytes: status
                .reclaimed_bytes
                .and_then(|value| value.try_into().ok()),
        })
    }
}
