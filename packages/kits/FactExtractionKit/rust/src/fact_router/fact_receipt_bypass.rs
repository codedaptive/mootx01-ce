#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FactReceiptBypass {
    On,
    #[default]
    Off,
}

impl FactReceiptBypass {
    /// The switch named `on` or `off`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
    /// Its setting name.
    pub fn name(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
        }
    }
    /// The line logged once for each finder member admitted without a receipt,
    /// the same text in both ports: `model` is the member's directory name,
    /// `charged_bytes` the admission figure (its installed file bytes).
    pub fn admission_line(model: &str, charged_bytes: i64) -> String {
        format!(
            "mootx01: {model} admitted without a receipt (fact_extraction.receipt_bypass on), \
             charged its installed file bytes: {charged_bytes}"
        )
    }
}
