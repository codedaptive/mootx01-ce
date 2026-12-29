// EstateOpenPostureKeyOrigin: how an encrypted posture's key was obtained.

/// How an encrypted posture's key was obtained, so a caller can tell the
/// operator what happened to it. Reported beside the posture by
/// `resolve_with_key_origin` and `resolve_file_with_key_origin`; the plaintext
/// postures have none. Mirrors Swift's `EstateOpenPosture.KeyOrigin`, and both
/// ports share these four cases so a caller matches one set. The Swift port
/// never reports the two restore cases, because Keychain custody keeps no
/// backup record (R-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateOpenPostureKeyOrigin {
    /// This call created the estate's first key (`create_install_key`).
    Minted,
    /// A key already held at the key path was used, read as it stood.
    Existing,
    /// The key file was absent and was rewritten from its backup record
    /// (K-6). The key is the backed-up one, not a new one.
    RecreatedFromBackup,
    /// The key file was present but unusable (unreadable or the wrong
    /// length). The key was taken from the backup record and the file was
    /// left exactly as found (K-2, K-6).
    RestoredFromBackup,
}
