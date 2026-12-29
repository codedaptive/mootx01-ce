use crate::v2::estate_diagnostics::{
    EstateDiagnosticsContext, EstateDiagnosticsFailure, EstateDiagnosticsGrant, EstateDiagnosticsSnapshot,
    EstateRebuildState, EstateTiming,
};
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;

use super::SelectedEstateDiagnosticsAuthority;

const SESSION_ID: &str = "selected-v2-public";

impl<'a> SelectedEstateDiagnosticsAuthority<'a> {
    pub fn new(registry: &'a EstateRegistry) -> Self { Self { registry } }

    pub(super) fn estate_id(&self) -> Uuid { Uuid::from_bytes(self.registry.default.handle.estate_uuid) }

    pub(super) fn grant(&self) -> EstateDiagnosticsGrant {
        EstateDiagnosticsGrant {
            estate_id: self.estate_id(),
            estate_name: self.registry.default.estate_name.clone(),
        }
    }

    pub(super) fn validate_context(&self, context: &EstateDiagnosticsContext) -> Result<(), EstateDiagnosticsFailure> {
        if context.caller_binding != self.registry.server_identity || context.session_id != SESSION_ID {
            return Err(EstateDiagnosticsFailure::operational(
                "access_denied",
                "The selected diagnostics context is not authorized.",
                false,
            ));
        }
        Ok(())
    }

    pub(super) fn base_snapshot(&self, mounted: bool) -> EstateDiagnosticsSnapshot {
        EstateDiagnosticsSnapshot {
            estate_id: self.estate_id(),
            estate_name: self.registry.default.estate_name.clone(),
            mounted,
            memories: Vec::new(),
            memory_count: 0,
            fact_count: 0,
            drains: Vec::new(),
            rebuild: EstateRebuildState::Idle,
            rebuild_progress: None,
            matrix: None,
            last_maintenance: None,
            timing: EstateTiming { watermark_ms: 0, truncated: false },
            // Populated by the Status arm via get_meta; left None for all
            // other operations (Ping, Map) which do not need the FDC floor.
            fdc_floor: None,
            // Same rule for the rest: the Status arm fills these, and the
            // operations that do not report them leave the base values. A
            // None trace count means "not read", never "no traces".
            recall_trace_count: None,
            sync_state: "local-only".to_owned(),
            drawer_rows: None,
            subjects_bearing: 0,
            subjects_eligible: 0,
            shared_content_migration: None,
            fact_confidence_floor: 0.0,
            encoders: Vec::new(),
            fact_models: Vec::new(),
        }
    }
}
