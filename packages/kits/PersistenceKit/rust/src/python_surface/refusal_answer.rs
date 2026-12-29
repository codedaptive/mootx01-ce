use super::storage_error_case::storage_error_case;
use crate::StorageError;
use serde_json::{json, Value};

pub(crate) struct RefusalAnswer {
    pub(crate) error: StorageError,
    pub(crate) version: Option<i32>,
}

impl From<StorageError> for RefusalAnswer {
    fn from(error: StorageError) -> Self {
        RefusalAnswer { error, version: None }
    }
}

impl RefusalAnswer {
    pub(crate) fn into_json(self) -> Value {
        let mut refusal = json!({"case": storage_error_case(&self.error), "message": self.error.to_string()});
        if let Some(version) = self.version {
            refusal["version"] = json!(version);
        }
        json!({ "error": refusal })
    }
}
