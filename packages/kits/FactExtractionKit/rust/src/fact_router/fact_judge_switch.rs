/// The judge stage switch, `fact_extraction.judge` or a judge manifest's
/// `default_switch` (`on` or `off`). Swift: `FactJudgeSwitch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactJudgeSwitch {
    On,
    Off,
}

impl FactJudgeSwitch {
    /// The switch named `on` or `off`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
    /// Its config and status name.
    pub fn name(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
        }
    }
}
