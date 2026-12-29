//! `TunnelRecord`, with `TunnelEndpoint` beside it: an endpoint is used only as
//! a record's `source` and `target` fields.

use serde::Deserialize;

/// One tunnel record from `tunnels.json`.
///
/// `id` and `created_at` are parsed so the record's shape is checked when it
/// is read, but no import logic uses them. They are underscore-prefixed to say
/// so, and the `serde(rename)` attributes keep the wire keys `id` and
/// `created_at`.
#[derive(Debug, Deserialize)]
pub(super) struct TunnelRecord {
    #[serde(rename = "id")]
    _id: String,
    pub(super) source: TunnelEndpoint,
    pub(super) target: TunnelEndpoint,
    pub(super) label: Option<String>,
    #[serde(rename = "created_at")]
    _created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct TunnelEndpoint {
    pub(super) wing: String,
    pub(super) room: String,
}
