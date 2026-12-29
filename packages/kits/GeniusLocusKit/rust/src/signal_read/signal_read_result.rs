// signal_read/signal_read_result.rs — SignalReadResult, a read's items and receipt.

use super::{SignalReadItem, SignalReadReceipt};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalReadResult {
    pub result_kind: String, pub items: Vec<SignalReadItem>, pub read_receipt: SignalReadReceipt,
}
