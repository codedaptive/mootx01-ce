//! The constructor of `V2WriteConfirmation` the reply builders share.
use serde_json::{Map, Value};

use super::V2WriteConfirmation;

impl V2WriteConfirmation {
    /// A reply with the data object `data` and the text `text`.
    pub(super) fn new(data: Map<String, Value>, text: impl Into<String>) -> Self {
        Self { data: Value::Object(data), text: text.into() }
    }
}
