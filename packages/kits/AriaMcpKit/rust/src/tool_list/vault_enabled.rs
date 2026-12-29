//! `vault_enabled`: whether the vault MCP tool surface is on.

/// True when the vault MCP tool surface is enabled.
///
/// Reads `MOOTX01_VAULT` from the process environment. Any value other than
/// the literal string `"0"` (including absent/empty) means vault is ON.
/// The daemon has this variable set from the install-time `--vault-on/--vault-off`
/// choice. Default is vault-on.
pub fn vault_enabled() -> bool {
    std::env::var("MOOTX01_VAULT")
        .map(|v| v != "0")
        .unwrap_or(true)
}
