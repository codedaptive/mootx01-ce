use std::time::Duration;

use super::EstateHost;

impl EstateHost {
    /// The fact-extraction cadence, which the test workers also sleep; never below one second.
    pub(super) fn duty_cadence(&self) -> Duration {
        Duration::from_secs(self.config.duty_cadence_secs.max(1))
    }

    /// The settings directory the settings-reading wiring uses.
    pub(super) fn settings_dir(&self) -> Option<&std::path::Path> {
        self.config.settings_directory.as_deref()
    }
}
