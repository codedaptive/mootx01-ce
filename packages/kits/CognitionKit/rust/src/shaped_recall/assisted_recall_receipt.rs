//! The assisted-recall receipt.

use genius_locus_kit::signal_read::SignalReadReceipt;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistedRecallReceipt {
    pub preset: String, pub status: String, pub fallback: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_receipt: Option<SignalReadReceipt>,
}
