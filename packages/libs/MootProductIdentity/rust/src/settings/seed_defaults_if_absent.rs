use super::encode_and_write::encode_and_write;
use super::read_config_root::read_config_root;
use std::path::Path;

pub fn seed_defaults_if_absent(
    config_dir: &Path,
    default_stats_store_path: &str,
) -> std::io::Result<bool> {
    let (resolved, root) = read_config_root(config_dir)?;
    let mut root = root.unwrap_or_default();
    let mut daemon = match root.get("daemon") {
        None => serde_json::Map::new(),
        Some(serde_json::Value::Object(map)) => map.clone(),
        Some(_) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "config.json daemon is not a JSON object",
            ))
        }
    };
    let existing = daemon
        .get("stats_store")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    if existing.is_some() {
        return Ok(true);
    }
    daemon.insert(
        "stats_store".to_owned(),
        serde_json::Value::String(default_stats_store_path.to_owned()),
    );
    root.insert("daemon".to_owned(), serde_json::Value::Object(daemon));
    std::fs::create_dir_all(config_dir).map_err(|e| {
        std::io::Error::new(e.kind(), format!("config.json could not be written: {e}"))
    })?;
    encode_and_write(&resolved, root)?;
    Ok(false)
}
