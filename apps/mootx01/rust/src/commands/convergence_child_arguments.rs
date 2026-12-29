//! commands/convergence_child_arguments.rs — the arguments `mootx01 upgrade`
//! gives its re-executed convergence child. The Swift port's
//! `UpgradeCommand+AgentsHold` gives the same arguments.

/// The re-executed child's arguments. `--yes` because the convergence pass
/// must never wait on a prompt; `--db` so it converges the estate this
/// process resolved; `--no-restart` when the operator passed it or when this
/// process holds the daemon down (the hold restarts it after the child, so
/// the child must not).
pub fn convergence_child_arguments(db: Option<&str>, no_restart: bool, agents_held: bool) -> Vec<String> {
    let mut arguments: Vec<String> = ["upgrade", "--converge-only", "--yes"].map(String::from).to_vec();
    if let Some(db) = db {
        arguments.extend(["--db".to_string(), db.to_string()]);
    }
    if no_restart || agents_held {
        arguments.push("--no-restart".into());
    }
    arguments
}

#[cfg(test)]
#[path = "convergence_child_arguments_tests.rs"]
mod tests;
