//! What one outcome spelling pass rewrote.

/// What one spelling pass rewrote.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DerivationOutcomeSpellingReport {
    /// `derivation_results` rows whose outcome was rewritten.
    pub results: usize,
    /// `derivation_acceptance` rows whose outcome was rewritten.
    pub acceptances: usize,
}
