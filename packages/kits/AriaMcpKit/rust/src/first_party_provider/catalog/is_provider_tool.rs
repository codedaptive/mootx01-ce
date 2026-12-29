//! Whether a tool name is one of the provider's operations.

use super::descriptor;

pub(crate) fn is_provider_tool(name: &str) -> bool {
    descriptor(name).is_some()
}
