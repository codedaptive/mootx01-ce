#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MonitoringMigrationArm {
    FlipOn,
    MarkUnknown,
    MarkDefault,
}

impl MonitoringMigrationArm {
    pub(crate) fn select(monitoring: Option<&str>, source: Option<&str>) -> Option<Self> {
        match (monitoring, source) {
            (Some("0"), Some("default")) => Some(Self::FlipOn),
            (Some("0"), None) => Some(Self::MarkUnknown),
            (_, None) => Some(Self::MarkDefault),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "monitoring_migration_arm_tests.rs"]
mod tests;
