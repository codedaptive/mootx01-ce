//! commands/convergence_child_command.rs — the `--converge-only` child process
//! the upgrade re-executes in the installed binary: its arguments, its hold
//! marker and its payload directory. The Swift port builds the same child
//! from `UpgradeCommand+AgentsHold.swift` (`convergenceChildArguments`,
//! `convergenceChildEnvironment`).

/// The `--converge-only` child of `binary`, not yet run. The arguments are
/// `convergence_child_arguments::convergence_child_arguments`: `--yes`, the estate
/// this one resolved, and `--no-restart` when the operator passed it or
/// `agents_held` (the caller's hold restarts the daemon after the child).
/// With `agents_held` the child's environment carries
/// `upgrade_agents_held::CHILD_ENV_KEY` = "1"; otherwise the key is removed
/// from it, so an inherited value never claims a hold. The payload directory
/// travels in the environment (`required_models::PAYLOAD_DIR_ENV`), which a
/// binary that predates it ignores, so a downgrade's re-exec still parses.
pub(super) fn convergence_child_command(binary: &std::path::Path, db: Option<&str>, no_restart: bool, agents_held: bool,
                             payload: &std::path::Path) -> std::process::Command {
    use super::convergence_child_arguments::convergence_child_arguments;
    use super::upgrade_agents_held::CHILD_ENV_KEY;
    let mut child = std::process::Command::new(binary);
    child.args(convergence_child_arguments(db, no_restart, agents_held))
        .env(super::required_models::PAYLOAD_DIR_ENV, payload);
    if agents_held { child.env(CHILD_ENV_KEY, "1"); } else { child.env_remove(CHILD_ENV_KEY); }
    child
}

#[cfg(test)]
#[path = "convergence_child_command_tests.rs"]
mod tests;
