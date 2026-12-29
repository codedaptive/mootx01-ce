//! The inherent impl of `InstallDepth`: the default and the `--mode` flag text.

use super::InstallDepth;

impl InstallDepth {
    /// Default depth (§4.4: Full Plugin). The `--yes` silent default and an
    /// empty depth prompt both resolve here.
    pub const DEFAULT: InstallDepth = InstallDepth::Plugin;

    /// Parse the `--mode` flag value; None for an unrecognised value.
    pub fn from_flag(s: &str) -> Option<InstallDepth> {
        match s.to_ascii_lowercase().as_str() {
            "server" => Some(InstallDepth::Server),
            "skills" => Some(InstallDepth::Skills),
            "plugin" => Some(InstallDepth::Plugin),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            InstallDepth::Server => "server",
            InstallDepth::Skills => "skills",
            InstallDepth::Plugin => "plugin",
        }
    }
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
