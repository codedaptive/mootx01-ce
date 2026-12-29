use std::path::Path;

use crate::core::depth;

/// Refresh only an enabled Codex plugin confirmed by the live registry.
pub fn refresh_installed_codex_plugin(home: &Path) {
    if depth::codex_cli_home_matches(home) {
        if let Err(e) = depth::apply_codex_plugin(home, false, true, &depth::ProcessCodexCliRunner) {
            println!("  ✗ Codex: could not update plugin: {e}");
        }
    }
}
