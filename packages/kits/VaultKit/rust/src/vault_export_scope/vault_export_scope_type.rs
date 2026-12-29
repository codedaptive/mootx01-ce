/// Controls which drawers are included in an export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VaultExportScope {
    /// Currently-believed drawers with any confirmation state and any trust
    /// level. Normal tier only (tier rules in the module doc).
    ///
    /// Filter chain:
    ///   `[CurrentlyBelieve, Any([UserConfirmed, Unconfirmed, AutomatedConfirmedOnly]),
    ///     Any([Trustworthy, RequiresConfirmation])]`
    ///
    /// An explicit opt-in: use this to export ALL currently-believed
    /// normal-tier content, not just the exportable-marked subset.
    Believed,

    /// `Believed` selection plus Private-tier (`Restricted`) drawers — the
    /// explicit scope option required for private-tier bulk export. Secret
    /// tier is still never included.
    ///
    /// Filter chain: identical to `Believed`; the tier widening happens in
    /// the bulk channel's partition (`includes_private_tier()`), not the
    /// chain.
    BelievedIncludingPrivate,

    /// Currently-believed drawers that are marked exportable (exportability
    /// == public_), with any confirmation state.
    ///
    /// This is the DEFAULT scope: a default disk export writes ONLY
    /// content explicitly marked exportable, never non-exportable/private rows.
    /// Broader scopes (`Believed`, `BelievedIncludingPrivate`) are explicit
    /// opt-ins.
    ///
    /// Filter chain:
    ///   `[Exportable, CurrentlyBelieve, Any([UserConfirmed, Unconfirmed, AutomatedConfirmedOnly])]`
    #[default]
    Exportable,

    /// Currently-believed drawers that are user-confirmed.
    ///
    /// Filter chain: `[UserConfirmed, CurrentlyBelieve]`
    Confirmed,

    /// Currently-believed drawers that are unconfirmed (the capture inbox).
    ///
    /// Filter chain: `[Unconfirmed, CurrentlyBelieve]`
    Unconfirmed,
}
