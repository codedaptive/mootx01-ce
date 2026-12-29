use std::io::ErrorKind;
use std::path::Path;

use super::repointed_text;

pub(crate) fn repoint_task_launcher(launcher: &Path, old_exe: &Path, new_exe: &Path) -> Result<bool, String> {
    let text = match std::fs::read_to_string(launcher) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("read {}: {error}", launcher.display())),
    };
    let Some(repointed) = repointed_text(&text, &old_exe.display().to_string(), &new_exe.display().to_string()) else {
        return Ok(false);
    };
    std::fs::write(launcher, repointed).map_err(|error| format!("write {}: {error}", launcher.display()))?;
    Ok(true)
}

#[cfg(test)]
#[path = "repoint_task_launcher_tests.rs"]
mod tests;
