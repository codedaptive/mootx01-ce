// `EstateLifecycleRequest`: the quiesce and drain request body.

use serde::{Deserialize, Serialize};

/// The body of a lifecycle verb (quiesce / drain): the estate UUID the action
/// targets. Deserialization ignores any other key in the body, so a body that
/// also carries `confirmName` decodes to the same request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstateLifecycleRequest {
    /// Target estate UUID (string form of the estate handle's UUID).
    #[serde(rename = "estateUUID")]
    pub estate_uuid: String,
}
