//! The envelope `error` value of `V2OperationalRefusal`.
use serde_json::{json, Value};

use super::V2OperationalRefusal;

impl V2OperationalRefusal {
    pub(super) fn as_value(&self) -> Value {
        let mut error = json!({
            "code": self.code,
            "message": self.message,
            "retryable": self.retryable,
        });
        if let Some(recovery) = &self.recovery {
            error
                .as_object_mut()
                .expect("fixed object literal")
                .insert("recovery".to_owned(), recovery.clone());
        }
        error
    }
}
