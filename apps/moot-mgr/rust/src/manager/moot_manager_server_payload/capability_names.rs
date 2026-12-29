use cognition_kit::capability::shipped_capabilities;

/// NeuronKit capabilities: sourced from CognitionKit's
/// `shipped_capabilities()` list, so no metrics dependency is required.
pub(super) fn capability_names() -> Vec<String> {
    shipped_capabilities()
        .iter()
        .map(|c| c.raw_value().to_string())
        .collect()
}
