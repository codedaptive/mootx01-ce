use serde_json::{json, Value};

use super::capabilities::capabilities;
use super::{capability_digest, CONTRACT_VERSION, PROVIDER_NAME, SUPPORTED_ARIA_VERSION};

pub fn discovery() -> Value {
    json!({
        "provider": *PROVIDER_NAME,
        "contract_version": *CONTRACT_VERSION,
        "aria_supported_version": *SUPPORTED_ARIA_VERSION,
        "capabilities": capabilities(),
        "capability_digest": capability_digest(),
    })
}
