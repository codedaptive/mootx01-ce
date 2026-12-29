/// How the router decides a vote passes. `Bins` is the default: a fixed cut
/// byte per (variant, template). `Curves` reads each (variant, template)
/// confidence curve as an integer table. Swift: `FactRouterThresholdMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FactRouterThresholdMode {
    Bins,
    Curves,
}

impl FactRouterThresholdMode {
    /// Both modes, in declaration order.
    pub const ALL: [FactRouterThresholdMode; 2] = [FactRouterThresholdMode::Bins, FactRouterThresholdMode::Curves];
    /// The mode named `bins` or `curves`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "bins" => Some(Self::Bins),
            "curves" => Some(Self::Curves),
            _ => None,
        }
    }
    /// Its config name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bins => "bins",
            Self::Curves => "curves",
        }
    }
}
