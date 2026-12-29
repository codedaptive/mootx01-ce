use std::path::Path;

use crate::core::mcp_ownership;

/// Skip competing direct wiring only for an installed, enabled client plugin
/// in daemon mode; `--no-daemon` always needs a direct stdio connection.
pub(super) fn should_skip_direct_wiring(client_id: &str, home: &Path, no_daemon: bool) -> bool {
    !no_daemon && mcp_ownership::owns_connection_for_client(client_id, home)
}
