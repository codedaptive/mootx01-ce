use serde_json::{json, Value};

use serving_lib::{JSONRPCError, JSONRPCErrorCode};

use super::json_path::json_path;
use super::v2_invalid_argument::V2InvalidArgument;

impl V2InvalidArgument {
    /// An `invalid_argument` error at `path` (bare, `now`, or JSONPath,
    /// `$.now`; [`json_path`] renders it once at emission) with `message`,
    /// which is also the JSON-RPC top-level message. No `allowed` and no
    /// `correction` until the builders below add them.
    pub fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: "invalid_argument".to_owned(),
            path: path.into(),
            message: message.into(),
            allowed: None,
            correction: None,
        }
    }

    /// Replace the default `invalid_argument` data code.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = code.into();
        self
    }

    /// The values the argument accepts, as `data.allowed`. Any order:
    /// [`V2InvalidArgument::data`] sorts them at emission.
    pub fn allowed(mut self, allowed: impl IntoIterator<Item = String>) -> Self {
        self.allowed = Some(allowed.into_iter().collect());
        self
    }

    /// The concrete fix a caller can apply, as `data.correction`.
    pub fn correction(mut self, correction: impl Into<String>) -> Self {
        self.correction = Some(correction.into());
        self
    }

    /// Re-root an error a nested object's decoder raised (its paths are
    /// relative to that object: `$`, `$.key`, `$.tags[0]`) under `parent`,
    /// the object's JSONPath in the arguments (`$.entries[0]`), so the fault
    /// names its full path (`$.entries[0].key`).
    pub fn nested(mut self, parent: &str) -> Self {
        let rendered = json_path(&self.path);
        self.path = format!("{parent}{}", &rendered[1..]);
        self
    }

    pub fn data(&self) -> Value {
        let mut value = json!({
            "code": self.code,
            "path": json_path(&self.path),
            "message": self.message,
        });
        let object = value.as_object_mut().expect("fixed object literal");
        if let Some(allowed) = &self.allowed {
            // Sort before serialising so the emission order is deterministic.
            // The Swift port sorts with String ordering, which compares
            // canonically equivalent (normalized) forms; Rust Vec<String>::sort()
            // compares UTF-8 bytes. Every shipped `allowed` value is ASCII
            // (composition names may include '+' and '-', and bm25 carries
            // digits), so the two orderings are identical and a client reading
            // allowed[0] gets the same value whichever port answered.
            let mut sorted = allowed.clone();
            sorted.sort();
            object.insert("allowed".to_owned(), json!(sorted));
        }
        if let Some(correction) = &self.correction {
            object.insert("correction".to_owned(), json!(correction));
        }
        value
    }

    /// The JSON-RPC error a client receives. The top-level message is the
    /// data message, so both ports answer a bad argument with the same bytes.
    pub fn into_jsonrpc_error(self) -> JSONRPCError {
        JSONRPCError {
            code: JSONRPCErrorCode::INVALID_PARAMS,
            message: self.message.clone(),
            data: Some(self.data()),
        }
    }
}
