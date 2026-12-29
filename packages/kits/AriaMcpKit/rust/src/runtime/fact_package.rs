/// A package key of the `fact_extraction` object: absent, or an absolute path
/// to an existing directory.
pub(super) fn fact_package(fact: Option<&serde_json::Map<String, serde_json::Value>>, key: &str, error: &'static str)
    -> Result<Option<std::path::PathBuf>, &'static str> {
    match fact.and_then(|fact| fact.get(key)) {
        None => Ok(None),
        Some(value) => match value.as_str().map(std::path::PathBuf::from) {
            Some(path) if path.is_absolute() && path.is_dir() => Ok(Some(path)),
            _ => Err(error),
        },
    }
}
