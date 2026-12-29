use uuid::Uuid;

/// All six diagnostics accept precisely one optional selector. The selected
/// surface resolves a missing selector through its typed access gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateDiagnosticsRequest {
    pub estate_id: Option<Uuid>,
}
