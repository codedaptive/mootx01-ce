//! commands/drain/owner.rs — `OWNER`, the host identity the drain opens its estate with.

/// Host identity for the open (matches the registry's production default). The
/// drain writes no memories, so this is cosmetic provenance only.
pub(super) const OWNER: &str = "aria-mcp-default";
