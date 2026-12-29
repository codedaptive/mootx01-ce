//! `DbCommand`: the `mootx01 db` subcommands.

#[derive(Debug, Clone, PartialEq)]
pub enum DbCommand {
    /// `value` is a bare name (registered, at the default location) or
    /// `<dir>/<name>` (unregistered, at that place). `no_encrypt` mirrors
    /// `install --no-encrypt` deliberately: the two estate-creating surfaces
    /// must not disagree about the default. `no_sensitive_tiers` creates the
    /// estate without setting the install's tier passwords, leaving any tier
    /// that has none sealed (ADR-025); without it, a terminal prompts for them.
    Create { value: String, no_encrypt: bool, no_sensitive_tiers: bool },
    /// Register an existing estate: the same `<value>` shape as create.
    Register { value: String },
    /// Forget a registered estate; its files are untouched.
    Unregister { name: String },
    List,
    Open { name: String },
    /// Add a registered estate to the catalog's mounted list. A resident
    /// started after this serves it beside the active estate.
    Mount { name: String },
    /// Remove a registered estate from the mounted list. The active estate is
    /// always mounted and cannot be removed.
    Unmount { name: String },
    /// Delete a registered estate. Requires the owner's secret-tier
    /// password; `yes` skips only the typed confirmation.
    Delete { name: String, yes: bool },
    /// Set or change the install's password for one sensitivity tier.
    SetPassword { tier: aria_mcp::sensitivity_grant_ledger::SensitivityTier },
}
