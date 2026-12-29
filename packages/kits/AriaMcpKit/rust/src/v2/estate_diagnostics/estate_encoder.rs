use serde::Serialize;

/// One encoder of the estate for one lane and the compute unit it runs on,
/// as `moot_estate_status` reports it under `encoders`: `kind` (`span` |
/// `cross`), `lane` (`recall` | `bulk`), `model_id`, `requested_unit`
/// (`neural-engine` | `gpu` | `cpu`: the lane's `encoder` setting), `unit`
/// (`neural-engine` | `gpu` | `cpu` | `not-loaded`) and `fallback_reason`
/// (omitted when there is none).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateEncoder {
    pub kind: String,
    pub lane: String,
    pub model_id: String,
    pub requested_unit: String,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
}
