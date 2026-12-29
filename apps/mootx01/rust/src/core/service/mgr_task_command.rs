//! The manager's logon-task action.

/// The logon-task action for the mgr: (execute, argument). The bearer token is
/// intentionally not embedded in the action; moot-mgr reads it from the
/// user-local token file written during Windows install.
pub fn mgr_task_command(mgr_binary_path: &str, _control_token: &str) -> (String, String) {
    (mgr_binary_path.to_string(), "serve".to_string())
}

#[cfg(test)]
#[path = "mgr_task_command_tests.rs"]
mod tests;
