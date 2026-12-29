//! `owns_connection_for_client`: plugin ownership of a client's connection, by its own files.

use std::path::Path;

use super::{owns_codex_connection, owns_connection, plugin_owned_clients};

/// Resolve a mapped client's installed-and-enabled plugin using its own files.
/// Unmapped clients never have plugin-owned connections.
pub fn owns_connection_for_client(client_id: &str, home: &Path) -> bool {
    let Some((_, plugin_id)) = plugin_owned_clients().iter().find(|(id, _)| *id == client_id) else {
        return false;
    };
    if client_id == "codex" {
        owns_codex_connection(plugin_id, home)
    } else {
        owns_connection(plugin_id, home)
    }
}

#[cfg(test)]
#[path = "owns_connection_for_client_tests.rs"]
mod tests;
