use uuid::Uuid;

use super::{
    EstateDiagnosticsContext, EstateDiagnosticsFailure, EstateDiagnosticsGrant, EstateDiagnosticsOperation,
    EstateDiagnosticsSnapshot,
};

/// The only production adapter seam. An implementation resolves and
/// revalidates access, then reads current GeniusLocus/Neuron state through
/// their typed APIs. `snapshot` is purpose-built data, never a runner
/// payload or text/JSON reparsing boundary.
pub trait EstateDiagnosticsAuthority: Send + Sync {
    fn authorize(
        &self,
        operation: EstateDiagnosticsOperation,
        requested_estate_id: Option<Uuid>,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateDiagnosticsGrant, EstateDiagnosticsFailure>;

    fn snapshot(
        &self,
        operation: EstateDiagnosticsOperation,
        grant: &EstateDiagnosticsGrant,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateDiagnosticsSnapshot, EstateDiagnosticsFailure>;

    fn revalidate(
        &self,
        operation: EstateDiagnosticsOperation,
        grant: &EstateDiagnosticsGrant,
        context: &EstateDiagnosticsContext,
    ) -> Result<(), EstateDiagnosticsFailure>;
}
