use crate::judge_vitisai::JudgeVitisai;
use crate::vitisai_config::vitisai_config;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn judge_vitisai_options(vitisai: Option<&JudgeVitisai>, cache_dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let Some(vitisai) = vitisai.filter(|_| cfg!(any(target_os = "windows", target_os = "linux"))) else { return Ok(BTreeMap::new()) };
    let bytes = serde_json::to_vec_pretty(&vitisai_config(&vitisai.experiment_features)).map_err(|error| error.to_string())?;
    let path = config_path(cache_dir, &bytes);
    let options = provider_options(vitisai, &path)?;
    write_once(&path, &bytes)?;
    Ok(options)
}

fn config_path(cache_dir: &Path, config: &[u8]) -> PathBuf {
    let digest = format!("{:x}", Sha256::digest(config));
    cache_dir.join("vitisai").join(format!("vaip_config_{}.json", &digest[..16]))
}

fn provider_options(vitisai: &JudgeVitisai, config_file: &Path) -> Result<BTreeMap<String, String>, String> {
    let config_file = config_file.to_str().ok_or_else(|| format!("{}: the path is not UTF-8", config_file.display()))?;
    let mut options = vitisai.provider_options.clone();
    options.insert("config_file".to_owned(), config_file.to_owned());
    Ok(options)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut temp = path.as_os_str().to_owned();
    temp.push(format!(".{}.{}.tmp", std::process::id(), TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)));
    PathBuf::from(temp)
}

fn write_once(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let failed = |at: &Path, error: std::io::Error| format!("{}: {error}", at.display());
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder).map_err(|error| failed(folder, error))?;
    if path.exists() {
        return Ok(());
    }
    let temp = temp_path(path);
    std::fs::write(&temp, bytes).map_err(|error| failed(&temp, error))?;
    match std::fs::rename(&temp, path) {
        Ok(()) => Ok(()),
        Err(_) if path.exists() => {
            let _ = std::fs::remove_file(&temp);
            Ok(())
        }
        Err(error) => Err(failed(path, error)),
    }
}

#[cfg(test)]
#[path = "judge_vitisai_options_tests.rs"]
mod tests;
