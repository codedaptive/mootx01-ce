//! `PersistedAuthorization`: the vault authorization sidecar,
//! `obsidian-authorization.json`.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

/// Swift's Codable `PersistedAuthorization`, key for key, so either port reads
/// the other's file. `needsRenewal` stays a JSON boolean: it is Swift's wire
/// key. `renewalReason` is left out when `None`, as Swift's encoder does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PersistedAuthorization {
    /// The bookmark bytes as received, in standard base64.
    pub(super) bookmark_data: String,
    pub(super) display_name: String,
    /// The estate that granted the authorization; it never crosses estates.
    #[serde(rename = "estateID", serialize_with = "write_estate_id", deserialize_with = "read_estate_id")]
    pub(super) estate_id: Uuid,
    pub(super) needs_renewal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) renewal_reason: Option<String>,
    /// The bookmark's file URL text, as `select_vault` received it.
    #[serde(rename = "vaultURL")]
    pub(super) vault_url: String,
}

/// Uppercase hyphenated text, as Swift's `UUID` encodes.
fn write_estate_id<S: Serializer>(estate_id: &Uuid, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&estate_id.to_string().to_uppercase())
}

/// Hyphenated text in either case, as Swift's `UUID(uuidString:)` reads it;
/// any other text makes the whole sidecar unreadable.
fn read_estate_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Uuid, D::Error> {
    let text = String::deserialize(deserializer)?;
    if text.len() != 36 {
        return Err(D::Error::custom("estateID is not a hyphenated UUID"));
    }
    Uuid::parse_str(&text).map_err(D::Error::custom)
}

#[cfg(test)] #[path = "persisted_authorization_tests.rs"] mod tests;
