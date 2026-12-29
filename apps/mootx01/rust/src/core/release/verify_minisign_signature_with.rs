//! Verifies a release signature with a given minisign program and bounds.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::minisign_constants::{MINISIGN_INSTALL_HINT, MINISIGN_PUBLIC_KEY};
use super::release_error::ReleaseError;
use super::stage_minisign_public_key;
use super::wait_for_minisign::wait_for_minisign;

/// Verify with the supplied program, leading arguments, and separate probe/verify
/// bounds. Tests can supply `/bin/sh` stubs; production supplies `minisign`.
/// After the probe, staging is beside the signature and cleanup is best effort.
pub(crate) fn verify_minisign_signature_with(
    minisign: &Path,
    leading_arguments: &[&std::ffi::OsStr],
    probe_timeout: Duration,
    verify_timeout: Duration,
    signed_file: &Path,
    sig_file: &Path,
) -> Result<(), ReleaseError> {
    // Guard 1: refuse verification while the embedded public key still carries the
    // PLACEHOLDER marker, so an unset key can never accept a signature.
    if MINISIGN_PUBLIC_KEY.contains("PLACEHOLDER") {
        return Err(ReleaseError::Checksum(
            "minisign public key is a PLACEHOLDER — signature verification not yet active. \
             Generate a real keypair: minisign -G -p distribution/minisign.pub -s /path/to/minisign.sec \
             then commit distribution/minisign.pub and add MINISIGN_SECRET_KEY to GitHub secrets."
                .into(),
        ));
    }

    // Guard 2: a missing binary gives install guidance; any probe exit status
    // establishes presence. Spawn and wait errors fail closed.
    let probe = Command::new(minisign)
        .args(leading_arguments)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let probe = match probe {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(ReleaseError::Network(MINISIGN_INSTALL_HINT.into()));
        }
        Err(e) => return Err(ReleaseError::Io(e)),
        Ok(child) => child,
    };
    wait_for_minisign(probe, probe_timeout, "--version probe")?;

    with_staged_minisign_key(sig_file, |key, stderr_path, stderr| {
        Command::new(minisign)
            .args(leading_arguments)
            .args([
                "-V",
                "-p",
                &key.display().to_string(),
                "-m",
                &signed_file.display().to_string(),
                "-x",
                &sig_file.display().to_string(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(stderr))
            .spawn()
            .map_err(ReleaseError::Io)
            .and_then(|child| {
                let status = wait_for_minisign(child, verify_timeout, "-V verification")?;
                if !status.success() {
                    let stderr = std::fs::read(stderr_path).unwrap_or_default();
                    return Err(ReleaseError::Checksum(format!(
                        "minisign signature verification FAILED for {}: {}",
                        signed_file.display(),
                        String::from_utf8_lossy(&stderr).trim()
                    )));
                }
                Ok(())
            })
    })
}

/// Stage the key and stderr capture beside the signature for `verify`, then
/// attempt to remove the files created here, returning verification's result unchanged.
/// If exclusive stderr creation fails, only key removal is attempted; the stderr entry is left alone.
fn with_staged_minisign_key(
    sig_file: &Path,
    verify: impl FnOnce(&Path, &Path, std::fs::File) -> Result<(), ReleaseError>,
) -> Result<(), ReleaseError> {
    // Stage the embedded public key beside the signature under a random name,
    // created exclusively at mode 0600 on Unix for `minisign -p`.
    let sig_dir = sig_file.parent().ok_or_else(|| {
        ReleaseError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "signature path {} has no parent directory to stage the minisign public key in",
                sig_file.display()
            ),
        ))
    })?;
    let tmp_key = sig_dir.join(format!("mootx01-minisign-pub-{}.pub", uuid::Uuid::new_v4()));
    stage_minisign_public_key(&tmp_key)?;
    let result = (|| {
        let tmp_stderr = tmp_key.with_extension("stderr");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let stderr = options.open(&tmp_stderr)?;
        let result = verify(&tmp_key, &tmp_stderr, stderr);
        let _ = std::fs::remove_file(&tmp_stderr);
        result
    })();

    let _ = std::fs::remove_file(&tmp_key);
    result
}

#[cfg(test)]
#[path = "verify_minisign_signature_with_tests.rs"]
mod tests;
