use uuid::Uuid;

/// The shared strict request shape for both cognition directories.
///
/// `verbose` remains accepted for source compatibility.
/// The selected v2 response always returns the complete typed directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CognitionCatalogRequest {
    pub verbose: bool,
    pub estate_id: Option<Uuid>,
}
