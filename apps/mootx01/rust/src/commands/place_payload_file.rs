use std::fs;
use std::path::{Path, PathBuf};

use super::os_error_text::os_error_text;
use super::payload_file_outcome::PayloadFileOutcome;

pub fn place_payload_file(dir: &Path, name: &str, staging_tag: &str, source_dirs: &[PathBuf]) -> PayloadFileOutcome {
    let target = dir.join(name);
    let own = canonical(dir);
    let source = source_dirs.iter()
        .filter(|source_dir| canonical(source_dir) != own)
        .map(|source_dir| source_dir.join(name))
        .find(|candidate| is_regular_file(candidate));
    let Some(source) = source else {
        return if is_regular_file(&target) { PayloadFileOutcome::Unchanged } else { PayloadFileOutcome::Missing };
    };
    if is_regular_file(&target) {
        if let (Ok(installed), Ok(wanted)) = (fs::read(&target), fs::read(&source)) {
            if installed == wanted { return PayloadFileOutcome::Unchanged; }
        }
    }
    replace(&target, &source, dir, staging_tag)
}

fn replace(target: &Path, source: &Path, dir: &Path, staging_tag: &str) -> PayloadFileOutcome {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let staging = dir.join(format!(".staging-{staging_tag}-{}-{nanos}", std::process::id()));
    if let Err(error) = fs::create_dir_all(dir).and_then(|()| fs::copy(source, &staging)) {
        let _ = fs::remove_file(&staging);
        return PayloadFileOutcome::Failed { reason: format!("{} could not be copied: {}", source.display(), os_error_text(&error)) };
    }
    if let Err(error) = fs::rename(&staging, target) {
        let _ = fs::remove_file(&staging);
        return PayloadFileOutcome::Failed { reason: format!("{} could not be replaced: {}", target.display(), os_error_text(&error)) };
    }
    PayloadFileOutcome::Placed
}

fn canonical(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).map(|m| m.file_type().is_file()).unwrap_or(false)
}
