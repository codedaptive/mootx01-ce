use super::encode_and_write::encode_and_write;
use super::read_config_root::read_config_root;
use super::setting_value::SettingValue;
use std::path::Path;

pub fn write_values<V: Clone + Into<SettingValue>>(config_dir: &Path, section: &str, values: &[(String, V)]) -> Result<(), String> {
    let (resolved, root) = read_config_root(config_dir).map_err(|e| e.to_string())?;
    let mut root = root.unwrap_or_default();
    let object = root.entry(section.to_owned()).or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
    let serde_json::Value::Object(object) = object else {
        return Err(format!("config.json {section} is not a JSON object"));
    };
    for (key, value) in values { object.insert(key.clone(), Into::<SettingValue>::into(value.clone()).into_json()); }
    std::fs::create_dir_all(config_dir).map_err(|e| format!("config.json could not be written: {e}"))?;
    encode_and_write(&resolved, root).map_err(|e| e.to_string())
}
