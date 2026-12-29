//! core/gate_liveness_exit/installed_configuration.rs — the installed host's
//! configuration, shared by `install` and `report`.

use std::sync::OnceLock;

use super::Configuration;

/// The installed host's configuration. AriaMcpKit takes a plain `fn` reporter,
/// which carries no state, so the configuration lives here.
pub(super) static CONFIGURATION: OnceLock<Configuration> = OnceLock::new();
