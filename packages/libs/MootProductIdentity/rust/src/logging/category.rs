// logging/category.rs — the logging category for a module and topic.

/// The category for a module, optionally narrowed to a topic: `Module`
/// without a topic or with an empty topic, `Module.Topic` with a nonempty
/// topic.
pub fn category(module: &str, topic: Option<&str>) -> String {
    match topic {
        Some("") | None => module.to_string(),
        Some(topic) => format!("{module}.{topic}"),
    }
}
