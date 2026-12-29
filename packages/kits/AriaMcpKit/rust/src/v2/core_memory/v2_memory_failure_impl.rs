use serde_json::Value;

use crate::v2::render::{refusal, V2OperationalRefusal, V2ResultMeta};

use super::v2_memory_failure::V2MemoryFailure;

impl V2MemoryFailure {
    pub fn not_found() -> Self {
        Self {
            code: "memory_not_found".to_owned(),
            // Deliberately does not name an id: hidden and absent rows have
            // exactly this public shape; both ports answer an unknown memory alike.
            message: "No authorized memory matched the requested reference.".to_owned(),
            retryable: false,
            recovery: None,
        }
    }

    pub(super) fn render(&self, tool: &str, meta: &V2ResultMeta) -> Value {
        refusal(tool, &V2OperationalRefusal {
            code: self.code.clone(),
            message: self.message.clone(),
            retryable: self.retryable,
            recovery: self.recovery.clone(),
        }, meta)
    }
}
