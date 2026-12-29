// EstateOpenPostureKind: which branch the posture decision took.

/// Which branch the decision took, so a caller can log it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateOpenPostureKind {
    /// No file yet; the key was loaded, restored from its backup, or created
    /// as the first key, and the estate will be created encrypted.
    NewEncrypted,
    /// No file yet; the estate will be created plaintext because it is
    /// transient or its manifest declares plaintext.
    NewPlaintextDeclared,
    /// The file is encrypted and its key loaded (or was restored from its
    /// backup) beside it.
    ExistingEncrypted,
    /// The file is plaintext and stays plaintext (see `encryption_pending`).
    ExistingPlaintext,
    /// The manifest records encryption off: the estate opens with no key, and none
    /// is loaded, restored or created.
    Off,
}
