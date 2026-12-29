//! `impl Default for ObsidianAdapter`: OKF-compatible mode.

use super::ObsidianAdapter;

impl Default for ObsidianAdapter {
    /// Default: OKF-compatible mode (`pure_obsidian_links = false`).
    fn default() -> Self {
        Self { pure_obsidian_links: false }
    }
}
