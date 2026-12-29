use genius_locus_kit::EstateHandle;
use locus_kit::filter::RecallFrame;
use uuid::Uuid;

/// The exact selected-estate proof consumed by a direct adapter.
#[derive(Debug, Clone, PartialEq)]
pub struct V2RecallLensAdmission {
    pub estate_id: Uuid,
    pub estate_handle: EstateHandle,
    pub caller_binding: String,
    pub authorization_generation: String,
    /// The caller's already-authorized recall scope. Lower adapters retain
    /// this frame instead of reconstructing an unscoped estate recall.
    pub authorization_frame: RecallFrame,
    pub now_millis: i64,
}
