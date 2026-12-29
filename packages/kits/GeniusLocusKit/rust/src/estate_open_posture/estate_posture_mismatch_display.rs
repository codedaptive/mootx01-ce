use std::fmt;

use super::EstatePostureMismatch;

impl fmt::Display for EstatePostureMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EncryptedDeclaredOnTransientEstate =>
                "the estate's manifest declares an encrypted estate, but the estate is transient: a transient estate \
                 carries no key and is never encrypted. Nothing was created or written: open it as a registered estate.",
            Self::EncryptedEstateKeyMissing =>
                "the estate's manifest declares a plaintext estate over an encrypted database file, and the estate's \
                 key is not held, so the encrypted posture cannot be recorded. Nothing was written: restore the estate's \
                 key, then run mootx01 upgrade again.",
            Self::PlaintextRequestedOnNonPlaintextFile =>
                "the request declares a plaintext estate, but the file is not a plaintext SQLite database \
                 (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, \
                 request the encrypted posture.",
            Self::EncryptedRequestedOnPlaintextFile =>
                "the request declares an encrypted estate, but the file is a plaintext SQLite database. \
                 A mount does not change the posture: request the plaintext posture the file has, or have the \
                 owner encrypt the estate with mootx01 upgrade.",
            Self::PlaintextDeclaredOnNonPlaintextFile =>
                "the estate's manifest declares a plaintext estate, but the file is not a plaintext SQLite database \
                 (encrypted, or not a database). The declaration is left in place: a plaintext declaration is \
                 cleared only over a plaintext or absent database file.",
            Self::KeyHeldForAbsentLegacyDatabase =>
                "the legacy estate's database file is absent or empty, but a key is held for it. The legacy estate \
                 is left where it is and no new key is minted: restore the legacy database file before the estate \
                 is opened.",
        })
    }
}
