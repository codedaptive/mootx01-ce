use super::DiagnosticsLifecycle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticsMemory {
    pub wing: String,
    pub room: String,
    pub lifecycle: DiagnosticsLifecycle,
    pub bulk_exportable: bool,
}
