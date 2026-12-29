use serde::Serialize;

/// One fact-chain model and the compute unit it loaded on, as
/// `moot_estate_status` reports it under `fact_models`: `model`,
/// `requested_unit` and `unit` (`neural-engine` | `gpu` | `cpu`), and
/// `fallback_reason` (omitted when it loaded on its preferred unit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateFactModel {
    pub model: String,
    pub requested_unit: String,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
}
