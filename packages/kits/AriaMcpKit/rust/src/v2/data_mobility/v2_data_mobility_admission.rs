//! `V2DataMobilityAdmission`: the selected-estate admission of one operation.

use genius_locus_kit::EstateHandle;
use uuid::Uuid;

/// Surface-owned proof that one operation may address the selected estate.
/// The context binds jobs and filesystem operations to the admitted caller;
/// callers never supply a substitute identity through tool arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2DataMobilityAdmission {
    pub estate_id: Uuid,
    pub estate_handle: EstateHandle,
    pub caller_binding: String,
    pub authorization_generation: String,
    pub now_millis: i64,
}
