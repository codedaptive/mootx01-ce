use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::core::clients::{supported, McpClient};
use crate::core::merge::repoint_client_entries;
use crate::core::service::{repoint_task_launcher, task_launcher_path, DAEMON_TASK, MGR_TASK};
use crate::core::local_app_data::local_app_data;
use crate::core::runs_inside::runs_inside;
use super::{legacy_install_dir, legacy_install_notice};

pub(super) fn converge_legacy_install(home: &Path, binary: &Path, config_dir: &Path) {
    if !binary.is_file() { return; }
    let legacy = legacy_install_dir(&local_app_data(home));
    let old_exe = legacy.join("mootx01.exe");
    let mut still_running = Vec::new();
    for task in [DAEMON_TASK, MGR_TASK] {
        if repoint_task(task, &old_exe, binary, config_dir) {
            println!("  ✓ task {task} now runs {}", binary.display());
        }
        if still_runs_inside(task, &legacy, config_dir) { still_running.push(task); }
    }
    let clients: Vec<(McpClient, PathBuf)> = supported()
        .into_iter()
        .filter_map(|client| client.config_path(home).map(|path| (client, path)))
        .collect();
    for line in repoint_client_entries(&clients, &old_exe, binary) {
        if line.starts_with("mootx01 upgrade: warning:") { eprintln!("{line}") } else { println!("{line}") }
    }
    let Some(bin_dir) = binary.parent() else { return };
    #[cfg(windows)]
    repoint_path(&legacy, bin_dir);
    if let Some(line) = legacy_install_notice(&legacy, bin_dir, &still_running) {
        println!("{line}");
    }
}

fn repoint_task(task: &str, old_exe: &Path, binary: &Path, config_dir: &Path) -> bool {
    let launcher = warned("task launcher", repoint_task_launcher(&task_launcher_path(config_dir, task), old_exe, binary));
    #[cfg(windows)]
    let actions = warned("task action", crate::core::service::repoint_task_actions(
        task, &old_exe.display().to_string(), &binary.display().to_string(),
    ));
    #[cfg(not(windows))]
    let actions = false;
    launcher || actions
}

fn still_runs_inside(task: &str, legacy: &Path, config_dir: &Path) -> bool {
    let launcher = warned("task launcher", launcher_runs_inside(&task_launcher_path(config_dir, task), legacy));
    #[cfg(windows)]
    let actions = warned("task action", crate::core::service::read_task_actions(task).map(|actions| {
        actions.iter().any(|(execute, arguments)| runs_inside(execute, legacy) || runs_inside(arguments, legacy))
    }));
    #[cfg(not(windows))]
    let actions = false;
    launcher || actions
}

fn launcher_runs_inside(launcher: &Path, legacy: &Path) -> Result<bool, String> {
    match std::fs::read_to_string(launcher) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        read => read.map(|text| runs_inside(&text, legacy)).map_err(|error| format!("read {}: {error}", launcher.display())),
    }
}

#[cfg(windows)]
fn repoint_path(legacy: &Path, bin_dir: &Path) {
    if !legacy.join("mootx01.exe").is_file() { return; }
    let expanded = legacy.display().to_string();
    let old_entries = [expanded.as_str(), r"%LOCALAPPDATA%\Programs\mootx01"];
    if warned("user PATH", crate::core::service::repoint_user_path(&old_entries, bin_dir)) {
        println!("  ✓ user PATH now holds {} in place of {}", bin_dir.display(), legacy.display());
    }
}

fn warned(what: &str, result: Result<bool, String>) -> bool {
    result.unwrap_or_else(|error| {
        eprintln!("mootx01 upgrade: warning: {what}: {error}");
        false
    })
}

#[cfg(test)]
#[path = "converge_legacy_install_tests.rs"]
mod tests;
