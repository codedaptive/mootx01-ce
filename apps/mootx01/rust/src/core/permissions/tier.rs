//! `Tier`, a tool's permission tier; its variant order is load-bearing.

/// A tool's permission tier (MOOTX01_CLI_SPEC § 5.24, "Client permission tiers").
///
/// The variant order is deliberate and load-bearing: it ascends by how much
/// the tier RESTRICTS, so the derived `Ord` gives `Allow < Ask < Deny` and
/// `grant_tiered` can resolve a disagreement between a tool's two namespace
/// entries with `.max()` — most restrictive wins. Reordering the variants
/// would silently invert that rule.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Tier {
    Allow,
    Ask,
    Deny,
}
