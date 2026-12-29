pub(super) fn is_hidden_or_traversal(name: &str) -> bool {
    name.starts_with('.') || name.contains("..")
}
