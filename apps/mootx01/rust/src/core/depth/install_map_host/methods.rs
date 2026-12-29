//! The inherent impl of `InstallMapHost`: plugin capability and the fallback note.

use super::InstallMapHost;

impl InstallMapHost {
    /// Mode-3 capable only for Family-A manifest bundles. Module-code (Cline,
    /// Hermes, opencode) and ide-config (Xcode) families ceil at Mode 2.
    pub fn supports_plugin(&self) -> bool {
        self.family == "manifestBundle"
    }

    /// Ceiling note printed when a plugin target falls back to skills (§4.4).
    pub fn fallback_reason(&self) -> &'static str {
        match self.family.as_str() {
            "moduleCode" => "no drop-in plugin format (module-host shim is out of scope)",
            "ideConfig" => "config-route only; full plug-in is roadmap 1.1",
            _ => "no plugin format on this host",
        }
    }
}
