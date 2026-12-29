//! `TransferFormat`: the format of a transfer source.

use serde_json::{json, Value};

/// A source file's format name and whether the daemon can import it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferFormat {
    pub name: String,
    pub recognized: bool,
}

impl TransferFormat {
    pub fn to_json(&self) -> Value {
        json!({"name": self.name, "recognized": self.recognized})
    }
}

#[cfg(test)] #[path = "transfer_format_tests.rs"] mod tests;
