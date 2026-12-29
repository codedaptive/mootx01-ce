//! `windows_claude_msix_package`: find the Claude Desktop Microsoft Store package directory.

use std::path::{Path, PathBuf};

/// Find the Claude Desktop MSIX (Microsoft Store) package directory under
/// `<localappdata>\Packages`, if the Store version is installed.
///
/// The Store build virtualizes its Roaming AppData into
/// `%LOCALAPPDATA%\Packages\Claude_<publisherHash>\LocalCache\Roaming\Claude\`,
/// so neither the Win32 install dir (`%LOCALAPPDATA%\AnthropicClaude`) nor the
/// Win32 config dir (`%APPDATA%\Claude`) exists for it. The `Claude_` prefix is
/// the MSIX package-family name; the publisher-hash suffix is stable per
/// publisher but matched by prefix so a re-publish under the same name still
/// resolves. Kept un-gated so the directory-scan logic is unit-testable on any
/// host; only the Windows call sites use it.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(super) fn windows_claude_msix_package(localappdata: &Path) -> Option<PathBuf> {
    std::fs::read_dir(localappdata.join("Packages"))
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("Claude_"))
                .unwrap_or(false)
        })
}

#[cfg(test)]
#[path = "windows_claude_msix_package_tests.rs"]
mod tests;
