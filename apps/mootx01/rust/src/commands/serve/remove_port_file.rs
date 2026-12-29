//! commands/serve/remove_port_file.rs — `remove_port_file`, the best-effort removal of the daemon port file.

use std::path::Path;

pub(super) fn remove_port_file(path: &Path) {
    let _ = std::fs::remove_file(path);
}
