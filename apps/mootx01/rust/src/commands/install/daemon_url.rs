use genius_locus_kit::EstateCatalog;

use crate::core::paths;

/// §3: clients are pointed at the resident daemon; resolve its URL from the
/// port file, falling back to the default 4242.
pub(super) fn daemon_url() -> String {
    let port = paths::read_port_file(&paths::daemon_port_file(&EstateCatalog::configuration_directory())).unwrap_or(4242);
    format!("http://127.0.0.1:{port}")
}
