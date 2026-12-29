use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstatePingData {
    pub estate_id: String,
    pub estate_name: String,
    pub state: &'static str,
    pub build_serial: String,
    /// Plugin/binary version-skew advisory. Omitted from the serialized
    /// object when no advisory was injected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_skew: Option<String>,
    /// Upstream-release advisory. Omitted from the serialized object when
    /// no provider was wired or the provider returned `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_available: Option<String>,
    /// Loud declaration that the estate has reached the LSA retrain document
    /// backstop (`LSA_RETRAINING_DOCUMENT_BACKSTOP`): its dense basis no
    /// longer retrains and recall is degraded until the estate is looked at.
    /// Omitted under the backstop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lsa_retraining_degraded: Option<String>,
}
