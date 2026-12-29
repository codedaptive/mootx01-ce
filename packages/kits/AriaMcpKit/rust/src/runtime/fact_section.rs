/// The `fact_extraction` object of a parsed `config.json`, `None` when the
/// file or the section is absent.
pub(super) fn fact_section(config: Option<&serde_json::Value>)
    -> Result<Option<&serde_json::Map<String, serde_json::Value>>, &'static str> {
    let Some(root) = config else { return Ok(None) };
    let root = root.as_object().ok_or("fact extraction configuration must be an object")?;
    match root.get("fact_extraction") {
        None => Ok(None),
        Some(fact) => Ok(Some(fact.as_object().ok_or("fact_extraction configuration must be an object")?)),
    }
}
