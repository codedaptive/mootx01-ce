use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateDiagnosticsGrant {
    pub estate_id: Uuid,
    pub estate_name: String,
}
