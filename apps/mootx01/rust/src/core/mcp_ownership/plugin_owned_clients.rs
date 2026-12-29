//! `plugin_owned_clients`: the client-to-plugin ownership table.

/// Return the supported client-to-plugin ownership table in stable order.
pub fn plugin_owned_clients() -> &'static [(&'static str, &'static str)] {
    &[("claude-code", "mootx01@mootx01"), ("codex", "mootx01@mootx01")]
}

#[cfg(test)]
#[path = "plugin_owned_clients_tests.rs"]
mod tests;
