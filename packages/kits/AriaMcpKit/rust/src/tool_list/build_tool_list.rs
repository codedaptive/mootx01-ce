//! `build_tool_list`: the v2 tool surface for `tools/list`.

/// Build the v2 tool surface for `tools/list`.
///
/// Delegates to `crate::v2::catalog::selected_tools()` which reads
/// `vault_enabled()` to decide whether to include the vault-gated tools.
/// Vault-gated tools are omitted when `MOOTX01_VAULT=0`.
pub fn build_tool_list() -> serde_json::Value {
    crate::v2::catalog::selected_tools()
}
