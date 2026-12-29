//! `impl ReviewKind`: wire strings and section titles.

use super::ReviewKind;

impl ReviewKind {
    /// Wire string as used in JSON and ID derivation — must match Swift rawValue.
    pub fn wire_str(self) -> &'static str {
        match self {
            ReviewKind::Morning  => "morning",
            ReviewKind::EndOfDay => "endOfDay",
            ReviewKind::Weekly   => "weekly",
        }
    }

    /// Parse from a JSON wire string.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "morning"  => Some(ReviewKind::Morning),
            "endOfDay" => Some(ReviewKind::EndOfDay),
            "weekly"   => Some(ReviewKind::Weekly),
            _          => None,
        }
    }

    /// Section title for this kind.
    pub(super) fn section_title(self) -> &'static str {
        match self {
            ReviewKind::Morning  => "First priorities",
            ReviewKind::EndOfDay => "Today's items",
            ReviewKind::Weekly   => "This week's items",
        }
    }
}
