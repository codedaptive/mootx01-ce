//! `DepthOutcome`, what the installer achieved for one client.

/// What the installer actually achieved for one client at the requested depth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepthOutcome {
    /// Server only: no skill payload for this client, or depth was `server`.
    Server,
    /// Skills (Mode 2): canonical SKILL.md written at this path.
    Skills(String),
    /// Plugin (Mode 3): native package installed at this path.
    Plugin(String),
    /// Plugin requested but the host has no plugin format — fell back to
    /// skills. (path, ceiling reason for reporting).
    PluginFellBackToSkills(String, String),
}
