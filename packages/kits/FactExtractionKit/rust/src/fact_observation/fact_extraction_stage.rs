/// A model stage of the selected-Tiny chain. Swift: `FactExtractionStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactExtractionStage {
    Find,
    Generate,
    Judge,
}

impl FactExtractionStage {
    /// The stage's wire name, as Swift's raw value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Generate => "generate",
            Self::Judge => "judge",
        }
    }
}
