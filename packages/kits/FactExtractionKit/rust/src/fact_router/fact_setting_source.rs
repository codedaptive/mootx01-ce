/// Where a fact chain stage switch's effective value came from: the estate
/// setting (`fact_extraction.threshold_mode`, `fact_extraction.judge`), the
/// installed package (the router config's `threshold_mode`, the judge
/// manifest's `default_switch`), or the default (`bins`, `off`) when neither
/// states one. Swift: `FactSettingSource`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactSettingSource {
    Setting,
    Package,
    Default,
}

impl FactSettingSource {
    /// Its status name: `setting`, `package` or `default` (Swift's raw value).
    pub fn name(self) -> &'static str {
        match self {
            Self::Setting => "setting",
            Self::Package => "package",
            Self::Default => "default",
        }
    }
}
