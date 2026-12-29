use uuid::Uuid;

use super::v2_content_kind::V2ContentKind;
use super::v2_exportability::V2Exportability;
use super::v2_sensitivity::V2Sensitivity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2FileMemoryRequest {
    pub estate_id: Option<Uuid>,
    pub content: String,
    pub subject: String,
    pub location: String,
    pub wing: Option<String>,
    pub sensitivity: Option<V2Sensitivity>,
    pub exportability: Option<V2Exportability>,
    pub kind: Option<V2ContentKind>,
    /// The concrete estate adapter performs the existing strict RFC-3339
    /// conversion before `CaptureFrame` construction; this boundary keeps the
    /// value typed as an optional event-time field rather than re-parsing it.
    pub event_time: Option<String>,
    pub impatient: bool,
}
