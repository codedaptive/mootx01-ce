// `EstateAdminResult`: an admin verb's result. Its refusal constructor is
// estate_admin_result_of.rs.

use serde::{Deserialize, Serialize};

/// The result of an admin verb. Carries `ok`/`detail` plus, on a successful
/// provision, the new estate's identity.
///
/// Custom serialization is NOT used: `estate_uuid`/`mount_state` serialize as
/// explicit JSON null when `None`, so the `ControlResponse` envelope can recover
/// `ok` from the encoded bytes uniformly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstateAdminResult {
    /// Whether the verb succeeded.
    pub ok: bool,
    /// Human-readable detail ("provisioned GLK estate …", "quiesced", an error).
    pub detail: String,
    /// The affected estate's UUID, when known. `None` on a request that failed
    /// before an estate could be identified (e.g. a malformed body).
    #[serde(rename = "estateUUID")]
    pub estate_uuid: Option<String>,
    /// The affected estate's current mount state after the verb, when known.
    #[serde(rename = "mountState")]
    pub mount_state: Option<String>,
}
