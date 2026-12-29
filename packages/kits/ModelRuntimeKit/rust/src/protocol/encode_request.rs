use serde::{Deserialize, Serialize};
use crate::HostedTextKind;

/// `encode`: `texts` through the span encoder `model` (its model id, e.g.
/// `arctic-embed-s-w60`), one vector per text, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodeRequest {
    pub model: String,
    pub text_kind: HostedTextKind,
    pub texts: Vec<String>,
}
