use super::BundleKind;

impl BundleKind {
    /// SQLite column value for this kind.
    pub fn as_str(self) -> &'static str {
        match self {
            BundleKind::ActiveA => "A",
            BundleKind::DepartedB => "B",
        }
    }

    /// Parse the column value back into a `BundleKind`. Returns `None`
    /// for any other string so callers can surface the corrupt-row
    /// case rather than silently coercing.
    ///
    /// Returns `Option<BundleKind>` rather than `Result<_, _>`, so this
    /// does not implement `std::str::FromStr` (different return type).
    /// The name matches Swift's `init(rawValue:)`, so both ports spell this lookup the same way.
    /// The allow attribute on this fn suppresses the lint about the similar name.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<BundleKind> {
        match s {
            "A" => Some(BundleKind::ActiveA),
            "B" => Some(BundleKind::DepartedB),
            _ => None,
        }
    }
}
