use locus_kit::filter::Filter;

use super::VaultExportScope;

impl VaultExportScope {
    /// Whether this scope includes Private-tier (`Restricted`) drawers in
    /// bulk export. True only for the explicit `BelievedIncludingPrivate`
    /// opt-in (Private tier is excluded from bulk channels by default). Secret
    /// tier is excluded regardless of scope.
    pub fn includes_private_tier(&self) -> bool {
        matches!(self, Self::BelievedIncludingPrivate)
    }

    /// The `Filter` chain this scope maps to.
    ///
    /// The chain is passed to `RecallFrame::filter_chain` by
    /// `DrawerMapping::export` with `Filter::SensitivityAtMost(Secret)`
    /// appended; the recall evaluator interprets the chain as an implicit
    /// AND. Per-axis defaults (trust, provenance) are supplied by the
    /// evaluator when the chain does not address an axis. Sensitivity is
    /// deliberately unaddressed here — the bulk channel enforces the
    /// tier rules after recall so per-tier exclusion counts are reported, never
    /// silent.
    pub fn filter_chain(&self) -> Vec<Filter> {
        match self {
            // currently-believed ∧ ANY confirmation state ∧ ANY trust.
            // The two scopes differ only in the tier partition
            // (`includes_private_tier`), not in the chain.
            VaultExportScope::Believed | VaultExportScope::BelievedIncludingPrivate => vec![
                Filter::CurrentlyBelieve,
                Filter::Any(vec![
                    Filter::UserConfirmed,
                    Filter::Unconfirmed,
                    Filter::AutomatedConfirmedOnly,
                ]),
                Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
            ],
            VaultExportScope::Exportable => vec![
                // exportability==public ∧ currently-believed ∧ ANY confirmation.
                // Trust from evaluator default.
                Filter::Exportable,
                Filter::CurrentlyBelieve,
                Filter::Any(vec![
                    Filter::UserConfirmed,
                    Filter::Unconfirmed,
                    Filter::AutomatedConfirmedOnly,
                ]),
            ],
            VaultExportScope::Confirmed => vec![
                // user-confirmed ∧ currently-believed.
                // Trust from evaluator default.
                Filter::UserConfirmed,
                Filter::CurrentlyBelieve,
            ],
            VaultExportScope::Unconfirmed => vec![
                // unconfirmed ∧ currently-believed (the capture inbox).
                // Trust from evaluator default.
                Filter::Unconfirmed,
                Filter::CurrentlyBelieve,
            ],
        }
    }

    /// Parse a scope from its string representation.
    ///
    /// Returns `None` when the string does not match a known scope. The caller
    /// is responsible for producing a clear error to the user.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "believed" => Some(Self::Believed),
            "believed-including-private" => Some(Self::BelievedIncludingPrivate),
            "exportable" => Some(Self::Exportable),
            "confirmed" => Some(Self::Confirmed),
            "unconfirmed" => Some(Self::Unconfirmed),
            _ => None,
        }
    }

    /// Return the string representation of this scope.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Believed => "believed",
            Self::BelievedIncludingPrivate => "believed-including-private",
            Self::Exportable => "exportable",
            Self::Confirmed => "confirmed",
            Self::Unconfirmed => "unconfirmed",
        }
    }

    /// All valid scope strings, for error message generation.
    pub fn all_strs() -> &'static [&'static str] {
        &[
            "believed",
            "believed-including-private",
            "exportable",
            "confirmed",
            "unconfirmed",
        ]
    }

    /// Every scope value, for exhaustive iteration in tests.
    pub fn all_cases() -> &'static [VaultExportScope] {
        &[
            Self::Believed,
            Self::BelievedIncludingPrivate,
            Self::Exportable,
            Self::Confirmed,
            Self::Unconfirmed,
        ]
    }
}
