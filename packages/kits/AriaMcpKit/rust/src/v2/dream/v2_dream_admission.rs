use genius_locus_kit::EstateHandle;
use uuid::Uuid;

/// Selected-estate proof handed to direct lower work without re-resolving a
/// caller-provided estate. `now_millis` is authority-owned and deterministic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2DreamAdmission {
    pub estate_id: Uuid,
    pub estate_handle: EstateHandle,
    pub caller_binding: String,
    pub authorization_generation: String,
    pub now_millis: i64,
    /// The dream session id, minted once per admitted `moot_dream` call by
    /// `mint_session_id` (the access surface mints it, never the
    /// algorithm). The cycle writes it into both bracket markers.
    pub session_id: String,
}
