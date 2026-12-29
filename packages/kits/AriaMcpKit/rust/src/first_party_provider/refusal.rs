//! The v2 refusal envelope of one provider call.

use serde_json::Value;

use crate::v2::render::{V2OperationalRefusal, V2ResultMeta};

pub(super) fn refusal(tool: &str, meta: &V2ResultMeta, code: &str, message: &str) -> Value {
    crate::v2::render::refusal(
        tool,
        &V2OperationalRefusal { code: code.to_owned(), message: message.to_owned(), retryable: false, recovery: None },
        meta,
    )
}
