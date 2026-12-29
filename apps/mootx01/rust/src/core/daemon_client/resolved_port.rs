//! The daemon port from the port file.

use crate::core::paths;

use super::default_port::DEFAULT_PORT;

/// Resolve the daemon port: the port file when present, else 4242.
pub fn resolved_port() -> u16 {
    paths::read_port_file(&paths::daemon_port_file(&genius_locus_kit::EstateCatalog::configuration_directory())).unwrap_or(DEFAULT_PORT)
}
