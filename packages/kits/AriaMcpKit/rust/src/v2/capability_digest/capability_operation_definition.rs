use serde_json::Value;

use super::CapabilityEffect;

/// Stable operation material supplied by the effective selected registry.
///
/// `availability` is the effective visibility decision, rather than the
/// volatile feature/lane inputs used to make it.  `help` and
/// `recipe_bindings` are optional for descriptors that do not support them;
/// their presence or absence is still represented canonically.
#[derive(Debug, Clone, PartialEq)]
pub struct CapabilityOperationDefinition {
    pub identity: String,
    pub name: String,
    pub effect: CapabilityEffect,
    pub availability: bool,
    pub input_schema: Value,
    pub output_schema: Value,
    pub help: Option<Value>,
    pub recipe_bindings: Vec<String>,
}
