// codechi:test rit
use super::*;
use crate::test_support::ScratchDir;
#[cfg(unix)]
use super::super::test_support::{assert_no_stub_remains, write_minisign_stub};
use super::super::test_support::write_release_files;

#[test]
fn verify_minisign_real_key_fails_closed_on_invalid_or_absent() {
    // The embedded public key is a real (non-placeholder) key, so the placeholder
    // guard does not fire here. Verification must fail closed when either
    // (a) the minisign binary is absent (the build environment — Guard 2), or
    // (b) the binary is present but the detached signature does not verify
    // against the bundled key (a forged/dummy .minisig). Either way the
    // function must return Err, never silently accept an unverified asset.
    assert!(
        !MINISIGN_PUBLIC_KEY.contains("PLACEHOLDER"),
        "this test asserts the real-key path; embedded key must not be the placeholder"
    );
    let tmp = ScratchDir::new("mootx01-minisig-test");
    std::fs::create_dir_all(&tmp).unwrap();
    let dummy_file = tmp.join("checksums.txt");
    let dummy_sig = tmp.join("checksums.txt.minisig");
    std::fs::write(&dummy_file, b"abc123  mootx01-v1.0.0-linux-x86_64.tar.gz\n").unwrap();
    std::fs::write(&dummy_sig, b"dummy sig content").unwrap();

    // Fail closed: absent binary (Guard 2) or non-verifying dummy signature.
    let result = verify_minisign_signature_with(
        Path::new("minisign"),
        &[],
        Duration::from_millis(1000),
        Duration::from_millis(1000),
        &dummy_file,
        &dummy_sig,
    );
    assert!(
        result.is_err(),
        "verify_minisign_signature must fail closed on an absent binary or an invalid signature"
    );
}

/// A `minisign -V` that never exits is killed at the 1000 ms verify bound,
/// and the release is refused with the verify timeout text (fail closed).
#[cfg(unix)]
#[test]
fn minisign_verify_that_never_exits_is_killed_at_the_bound() {
    let dir = ScratchDir::new("mootx01-minisign-verify-stall");
    std::fs::create_dir_all(&dir).unwrap();
    let pidfile = dir.join("verify.pid");
    // Only -V stalls. Both shell-stub stages use one-second test bounds,
    // so a stuck probe cannot spend the production wait.
    let stub = write_minisign_stub(
        &dir,
        &format!(
            "case \"$1\" in --version) exit 0;; esac\necho $$ > \"{}\"\nexec \"{}\" 120",
            pidfile.display(),
            dir.join("stall-sleep").display()
        ),
    );
    let (signed, sig) = write_release_files(&dir);

    let started = std::time::Instant::now();
    let result = verify_minisign_signature_with(
        Path::new("/bin/sh"),
        &[stub.as_os_str()],
        Duration::from_millis(1000),
        Duration::from_millis(1000),
        &signed,
        &sig,
    );
    let elapsed = started.elapsed();
    assert_no_stub_remains(&dir, &pidfile);

    match result {
        Err(ReleaseError::Checksum(msg)) => assert_eq!(
            msg,
            "minisign -V verification timed out after 1000 ms and was killed; release signature not verified"
        ),
        other => panic!("expected the verify timeout as a Checksum error, got {other:?}"),
    }
    assert!(
        elapsed >= Duration::from_secs(1),
        "returned before the 1000 ms bound: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(30),
        "took {elapsed:?} to kill a 1000 ms bound (stub stalls for 120 s)"
    );
}

/// A `minisign --version` probe that never exits is killed at the 1000 ms
/// probe bound, and the release is refused with the probe timeout text (fail closed).
#[cfg(unix)]
#[test]
fn minisign_version_probe_that_never_exits_is_killed_at_the_bound() {
    let dir = ScratchDir::new("mootx01-minisign-probe-stall");
    std::fs::create_dir_all(&dir).unwrap();
    let pidfile = dir.join("probe.pid");
    let stub = write_minisign_stub(
        &dir,
        &format!(
            "echo $$ > \"{}\"\nexec \"{}\" 120",
            pidfile.display(),
            dir.join("stall-sleep").display()
        ),
    );
    let (signed, sig) = write_release_files(&dir);

    let started = std::time::Instant::now();
    let result = verify_minisign_signature_with(
        Path::new("/bin/sh"),
        &[stub.as_os_str()],
        Duration::from_millis(1000),
        Duration::from_millis(1000),
        &signed,
        &sig,
    );
    let elapsed = started.elapsed();
    assert_no_stub_remains(&dir, &pidfile);

    match result {
        Err(ReleaseError::Checksum(msg)) => assert_eq!(
            msg,
            "minisign --version probe timed out after 1000 ms and was killed; release signature not verified"
        ),
        other => panic!("expected the probe timeout as a Checksum error, got {other:?}"),
    }
    assert!(
        elapsed >= Duration::from_secs(1),
        "returned before the 1000 ms bound: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(30),
        "took {elapsed:?} to kill a 1000 ms bound (stub stalls for 120 s)"
    );
}

/// With no `minisign` to spawn, the error is the install hint, byte for byte.
#[test]
fn absent_minisign_gives_the_install_hint() {
    let dir = ScratchDir::new("mootx01-minisign-absent");
    std::fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("minisign-not-installed");
    let (signed, sig) = write_release_files(&dir);

    match verify_minisign_signature_with(
        &missing,
        &[],
        Duration::from_millis(1000),
        Duration::from_millis(1000),
        &signed,
        &sig,
    ) {
        Err(ReleaseError::Network(msg)) => assert_eq!(
            msg,
            "minisign is required for release signature verification but was not found. Install minisign: Debian/Ubuntu: apt-get install minisign | Arch: pacman -S minisign | Fedora: dnf install minisign | Homebrew: brew install minisign | Source: https://github.com/jedisct1/minisign"
        ),
        other => panic!("expected the install hint as a Network error, got {other:?}"),
    }
}

/// Staging supplies the public key and stderr capture beside the signature,
/// then removes both for the success and error cases exercised here. The timeout
/// case constructs an error like the verifier's; it does not run a process.
#[cfg(unix)]
#[test]
fn minisign_key_is_staged_beside_the_signature_and_removed_on_every_path() {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;

    let cases = [
        ("accepted", None),
        (
            "rejected",
            Some("minisign signature verification FAILED for checksums.txt: invalid signature"),
        ),
        (
            "stalled-and-killed",
            Some("minisign -V verification timed out after 1000 ms and was killed; release signature not verified"),
        ),
    ];
    for (case, expected_error) in cases {
        let dir = ScratchDir::new(&format!("mootx01-minisign-beside-{case}"));
        std::fs::create_dir_all(&dir).unwrap();
        let (_, sig) = write_release_files(&dir);
        let mut recorded = None;

        let result = with_staged_minisign_key(&sig, |key, stderr, mut stderr_file| {
            let key_exists = key.exists();
            let stderr_exists = stderr.exists();
            let key_mode = std::fs::metadata(key).unwrap().permissions().mode() & 0o777;
            let key_bytes = std::fs::read(key).unwrap();
            let stderr_mode = std::fs::metadata(stderr).unwrap().permissions().mode() & 0o777;
            stderr_file.write_all(b"captured stderr").unwrap();
            let stderr_bytes = std::fs::read(stderr).unwrap();
            recorded = Some((
                key.to_path_buf(), stderr.to_path_buf(), key_exists, stderr_exists,
                key_mode, key_bytes, stderr_mode, stderr_bytes,
            ));
            match expected_error {
                None => Ok(()),
                Some(message) => Err(ReleaseError::Checksum(message.to_owned())),
            }
        });

        match (result, expected_error) {
            (Ok(()), None) => {}
            (Err(ReleaseError::Checksum(message)), Some(expected)) => {
                assert_eq!(message, expected, "{case}: verification error changed");
            }
            (result, _) => panic!("{case}: unexpected verification result: {result:?}"),
        }
        let (key, stderr, key_exists, stderr_exists, key_mode, key_bytes, stderr_mode, stderr_bytes) =
            recorded.expect("verification closure must run");
        assert!(key_exists, "{case}: key must exist during verification");
        assert!(stderr_exists, "{case}: stderr capture must exist during verification");
        assert_eq!(key.parent(), sig.parent(), "{case}: key directory");
        assert_eq!(stderr.parent(), sig.parent(), "{case}: stderr directory");
        assert_eq!(key_mode, 0o600, "{case}: key mode");
        assert_eq!(stderr_mode, 0o600, "{case}: stderr mode");
        assert_eq!(key_bytes, MINISIGN_PUBLIC_KEY.as_bytes(), "{case}: key bytes");
        assert_eq!(stderr_bytes, b"captured stderr", "{case}: stderr file handle");
        let key_stem = key.file_stem().unwrap().to_str().unwrap();
        let key_uuid = key_stem.strip_prefix("mootx01-minisign-pub-").unwrap();
        assert!(uuid::Uuid::parse_str(key_uuid).is_ok(), "{case}: key UUID");
        assert_eq!(key.extension().unwrap(), "pub", "{case}: key extension");
        assert_eq!(stderr.file_stem(), key.file_stem(), "{case}: stderr stem");
        assert_eq!(stderr.extension().unwrap(), "stderr", "{case}: stderr extension");
        assert!(!key.exists(), "{case}: key must be removed");
        assert!(!stderr.exists(), "{case}: stderr capture must be removed");

        let leftovers: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("mootx01-minisign-pub-"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "{case}: staged key entries remain in the signature directory: {leftovers:?}"
        );
    }
}
