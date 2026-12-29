use super::*;

/// How `db create` settles the install's tier passwords (ADR-025).
pub(crate) enum TierEntry<'a> {
    /// `--no-sensitive-tiers`: set nothing; a tier with no password stays
    /// sealed. The sidecar is not read.
    Sealed,
    /// stdin is a terminal: prompt for every tier that has no password yet.
    Prompt(PasswordReader<'a>),
    /// stdin is not a terminal and no flag: set nothing, print a notice
    /// naming the tiers left sealed.
    NotTerminal,
}
