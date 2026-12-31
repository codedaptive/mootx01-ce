use super::*;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum StatsStoreUpgradeRoutes {
    EstateOnly,
    PlacedChild,
    Check,
    Plain,
}

impl StatsStoreUpgradeRoutes {
    pub(super) fn select(backfill_only: bool, transient: bool, converge_only: bool, check: bool) -> Self {
        if !runs_install_routine(backfill_only, transient) {
            Self::EstateOnly
        } else if converge_only {
            Self::PlacedChild
        } else if check {
            Self::Check
        } else {
            Self::Plain
        }
    }

    pub(super) fn already_current(
        hold: Option<crate::commands::upgrade_agents_hold::UpgradeAgentsHold>,
        no_restart: bool,
        converge: impl FnOnce(bool) -> UpgradeResult,
    ) -> std::process::ExitCode {
        under_agents_hold(hold, |held| {
            set_agents_held_by_upgrade(held);
            let converged = converge(no_restart || held);
            set_agents_held_by_upgrade(false);
            ExitCode::from(if report_upgrade_result(converged) { exit::OK } else { exit::FAILURE })
        })
    }
}
