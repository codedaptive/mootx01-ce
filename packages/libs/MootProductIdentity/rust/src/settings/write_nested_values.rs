use super::encode_and_write::encode_and_write;
use super::read_config_root::read_config_root;
use super::set_at_paths::set_at_paths;
use std::path::Path;

pub fn write_nested_values(config_dir: &Path, values: &[(&[&str], &str)]) -> Result<(), String> {
    let (resolved, root) = read_config_root(config_dir).map_err(|e| e.to_string())?;
    let mut root = root.unwrap_or_default();
    set_at_paths(&mut root, values)?;
    std::fs::create_dir_all(config_dir).map_err(|e| format!("config.json could not be written: {e}"))?;
    encode_and_write(&resolved, root).map_err(|e| e.to_string())
}
