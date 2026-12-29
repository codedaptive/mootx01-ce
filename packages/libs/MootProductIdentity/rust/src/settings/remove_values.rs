use super::encode_and_write::encode_and_write;
use super::read_config_root::read_config_root;
use std::path::Path;

pub fn remove_values(config_dir: &Path, section: &str, keys: &[&str]) -> Result<(), String> {
    let (resolved, root) = read_config_root(config_dir).map_err(|e| e.to_string())?;
    let Some(mut root) = root else { return Ok(()) };
    let Some(object) = root.get_mut(section) else { return Ok(()) };
    let serde_json::Value::Object(object) = object else {
        return Err(format!("config.json {section} is not a JSON object"));
    };
    if !keys.iter().any(|key| object.contains_key(*key)) {
        return Ok(());
    }
    for key in keys { object.remove(*key); }
    if object.is_empty() { root.remove(section); }
    encode_and_write(&resolved, root).map_err(|e| e.to_string())
}
