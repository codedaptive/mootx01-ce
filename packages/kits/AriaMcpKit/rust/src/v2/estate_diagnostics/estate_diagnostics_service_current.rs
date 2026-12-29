use super::{
    EstateDiagnosticsAuthority, EstateDiagnosticsContext, EstateDiagnosticsFailure, EstateDiagnosticsGrant,
    EstateDiagnosticsOperation, EstateDiagnosticsRequest, EstateDiagnosticsService, EstateDiagnosticsSnapshot,
};

impl<P: EstateDiagnosticsAuthority> EstateDiagnosticsService<P> {
    pub(super) fn current(
        &self,
        operation: EstateDiagnosticsOperation,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<(EstateDiagnosticsGrant, EstateDiagnosticsSnapshot), EstateDiagnosticsFailure> {
        let grant = self.authority.authorize(operation, request.estate_id, context)?;
        let snapshot = self.authority.snapshot(operation, &grant, context)?;
        if snapshot.estate_id != grant.estate_id || snapshot.estate_name != grant.estate_name {
            return Err(EstateDiagnosticsFailure::operational(
                "estate_unavailable",
                "The selected estate changed during diagnostics.",
                true,
            ));
        }
        self.authority.revalidate(operation, &grant, context)?;
        Ok((grant, snapshot))
    }
}
