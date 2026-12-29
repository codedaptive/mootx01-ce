use super::is_python_space;

/// `text.strip()` as Python does it.
pub fn python_strip(text: &str) -> &str {
    text.trim_matches(is_python_space)
}
