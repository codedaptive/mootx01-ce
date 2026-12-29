use serde_json::{json, Value};

use super::{capability_digest, CONTRACT_VERSION, SUPPORTED_ARIA_VERSION};

pub fn compatibility() -> Value {
    json!({
        "contract_version": *CONTRACT_VERSION,
        "aria_supported_version": *SUPPORTED_ARIA_VERSION,
        "capability_digest": capability_digest(),
    })
}
