//! The orchestration service bound to one selected estate and one provider.
use uuid::Uuid;

pub struct V2OrchestrationService<P> { pub(super) selected_estate_id: Uuid, pub(super) provider: P }
