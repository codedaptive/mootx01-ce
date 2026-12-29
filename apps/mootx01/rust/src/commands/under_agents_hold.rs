//! commands/under_agents_hold.rs — the upgrade's place-and-converge body run
//! inside the daemon hold, or under the running daemon when there is no hold.

use std::process::ExitCode;

use crate::exit;

/// Runs `body` inside `hold` (production passes
/// `upgrade_agents_hold_platform::platform_agents_hold`), passing whether
/// the hold has the daemon stopped. The hold stops the daemon before any
/// binary is placed and restarts it once after `body`; a daemon that will not
/// stop fails the upgrade with nothing placed. With no hold (`--no-restart`,
/// or no service manager the upgrade drives) `body` runs under the running
/// daemon, and the convergence's own install routine restarts it unless
/// `--no-restart`.
pub(super) fn under_agents_hold(hold: Option<super::upgrade_agents_hold::UpgradeAgentsHold>,
                     body: impl FnOnce(bool) -> ExitCode) -> ExitCode {
    let Some(hold) = hold else { return body(false) };
    hold.around(&mut |line| println!("{line}"), || body(true)).unwrap_or_else(|refused| {
        eprintln!("mootx01 upgrade: {refused}");
        ExitCode::from(exit::FAILURE)
    })
}

#[cfg(test)]
#[path = "under_agents_hold_tests.rs"]
mod tests;
