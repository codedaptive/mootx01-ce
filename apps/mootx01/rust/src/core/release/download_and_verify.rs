//! Downloads, verifies and extracts a release.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::platform::platform;
use super::release_asset_name::release_asset_name;
use super::release_curl::release_curl;
use super::release_error::ReleaseError;
use super::repo::REPO;
use super::sha256_hex::sha256_hex;
use super::validate_tarball_links::validate_tarball_links;
use super::validate_tarball_members::validate_tarball_members;
use super::verify_minisign_signature::verify_minisign_signature;

/// Download the release asset + checksums into a temp dir, verify SHA-256,
/// verify the minisign Ed25519 signature of checksums.txt, validate archive
/// members (zip-slip prevention), extract, and return the path to the extracted
/// `mootx01` binary. The temp dir is returned alongside so the caller controls
/// its lifetime.
pub fn download_and_verify(version: &str) -> Result<(PathBuf, PathBuf), ReleaseError> {
    let (os, arch) = platform();
    let asset = release_asset_name(version, os, arch);
    // Stable releases are tagged "vX.Y.Z"; candidate builds are tagged bare
    // ("X.Y.Z-beta-NN", VERSIONING.md §2.5) because a leading `v` would trip
    // the signed-release pipeline, so the `v` prefix is never added to one.
    // The `v` is added only when the version is not prerelease-shaped.
    let tag = if version.contains('-') {
        version.to_string()
    } else {
        format!("v{version}")
    };
    let base = format!("https://github.com/{REPO}/releases/download/{tag}");

    let tmp = secure_upgrade_temp_dir()?;
    let tarball = tmp.join(&asset);
    let checks = tmp.join("checksums.txt");

    curl_to_file(&format!("{base}/{asset}"), &tarball)?;
    curl_to_file(&format!("{base}/checksums.txt"), &checks)?;

    // Verify step 1: find the asset's line in checksums.txt, compare SHA-256.
    let expected = std::fs::read_to_string(&checks)?
        .lines()
        .find(|l| l.contains(&asset))
        .and_then(|l| l.split_whitespace().next().map(String::from))
        .ok_or_else(|| {
            ReleaseError::Checksum(format!("no checksum for {asset} in checksums.txt"))
        })?;
    let actual = sha256_hex(&tarball)?;
    if !actual.eq_ignore_ascii_case(&expected) {
        return Err(ReleaseError::Checksum(format!(
            "checksum mismatch for {asset}: expected {expected}, got {actual}. Aborting."
        )));
    }

    // Verify step 2: minisign Ed25519 signature of checksums.txt.
    // Provides an independent trust root beyond the TLS transport (same role as
    // macOS Developer ID / Windows Authenticode on those platforms).
    // Fail-closed: if the public key is a PLACEHOLDER or minisign is absent, abort.
    // The .minisig file is downloaded from the same release location as all assets.
    let checksums_sig = tmp.join("checksums.txt.minisig");
    curl_to_file(&format!("{base}/checksums.txt.minisig"), &checksums_sig)?;
    verify_minisign_signature(&checks, &checksums_sig)?;

    validate_tarball_members(&tarball)?;
    validate_tarball_links(&tarball)?;

    let status = Command::new("tar")
        .args(["-xf", &tarball.display().to_string(), "-C", &tmp.display().to_string()])
        .status()
        .map_err(|e| ReleaseError::Network(format!("cannot run tar: {e}")))?;
    if !status.success() {
        return Err(ReleaseError::Network(format!("tar extraction failed for {asset}")));
    }

    let bin_name = if cfg!(target_os = "windows") { "mootx01.exe" } else { "mootx01" };
    let binary = tmp.join(bin_name);
    if !binary.exists() {
        return Err(ReleaseError::Network(format!(
            "extracted archive does not contain {bin_name}"
        )));
    }
    Ok((binary, tmp))
}

/// Create an isolated, private temporary directory for upgrade downloads.
///
/// Uses pid + nanosecond timestamp + sequential attempt counter to guarantee
/// uniqueness even under concurrent invocations. On Unix, restricts permissions
/// to 0o700 so other users on the same machine cannot read partially-downloaded
/// release artifacts before checksum verification completes.
fn secure_upgrade_temp_dir() -> Result<PathBuf, ReleaseError> {
    let base = std::env::temp_dir();
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    for attempt in 0..1000_u16 {
        let dir = base.join(format!("mootx01-upgrade-{pid}-{nanos}-{attempt}"));
        match std::fs::create_dir(&dir) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
                }
                return Ok(dir);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(ReleaseError::Io(e)),
        }
    }

    Err(ReleaseError::Io(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not create a private upgrade temp directory",
    )))
}

fn curl_to_file(url: &str, dest: &Path) -> Result<(), ReleaseError> {
    let out = release_curl()
        .args([url, "-o", &dest.display().to_string()])
        .output()
        .map_err(|e| ReleaseError::Network(format!("cannot run curl: {e}")))?;
    if !out.status.success() {
        return Err(ReleaseError::Network(format!(
            "download failed for {url}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "download_and_verify_tests.rs"]
mod tests;
