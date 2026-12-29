/// `config.json` in the settings directory `dir`, parsed, or `None` when it
/// does not exist. A file that cannot be read is
/// "fact extraction configuration is unreadable"; one that repeats a key in an
/// object is "fact extraction configuration repeats a key" (serde_json keeps a
/// repeated key's last value and Foundation its first, so the ports would
/// read different switches; `json_has_duplicate_keys`); one that does not
/// parse is "fact extraction configuration must be an object".
pub fn read_fact_config(dir: &std::path::Path) -> Result<Option<serde_json::Value>, &'static str> {
    let bytes = match std::fs::read(dir.join("config.json")) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("fact extraction configuration is unreadable"),
    };
    // Well formed and parsed before the repeat check, so text either port's parser
    // would read differently, or not at all, is refused the same way in both ports.
    if !fact_extraction_kit::json_is_well_formed(&bytes) {
        return Err("fact extraction configuration must be an object");
    }
    let value = serde_json::from_slice::<serde_json::Value>(&bytes)
        .map_err(|_| "fact extraction configuration must be an object")?;
    if fact_extraction_kit::json_has_duplicate_keys(&bytes) {
        return Err("fact extraction configuration repeats a key");
    }
    Ok(Some(value))
}
