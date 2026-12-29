// codechi:test zut
use genius_locus_kit::EstatePostureMismatch::*;

use super::refusal_line;
use crate::commands::serve::EstateOpenError;

#[test]
fn requested_posture_lines() {
    let rows = [
        (
            "serve",
            PlaintextRequestedOnNonPlaintextFile,
            "mootx01 serve: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture.",
        ),
        (
            "serve",
            EncryptedRequestedOnPlaintextFile,
            "mootx01 serve: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
        (
            "dream",
            PlaintextRequestedOnNonPlaintextFile,
            "mootx01 dream: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture.",
        ),
        (
            "dream",
            EncryptedRequestedOnPlaintextFile,
            "mootx01 dream: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
        (
            "drain",
            PlaintextRequestedOnNonPlaintextFile,
            "mootx01 drain: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture.",
        ),
        (
            "drain",
            EncryptedRequestedOnPlaintextFile,
            "mootx01 drain: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
        (
            "reindex",
            PlaintextRequestedOnNonPlaintextFile,
            "mootx01 reindex: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture.",
        ),
        (
            "reindex",
            EncryptedRequestedOnPlaintextFile,
            "mootx01 reindex: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
        (
            "upgrade",
            PlaintextDeclaredOnNonPlaintextFile,
            "mootx01 upgrade: estate posture refused: the estate's manifest declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). The declaration is left in place: a plaintext declaration is cleared only over a plaintext or absent database file.",
        ),
        (
            "install",
            KeyHeldForAbsentLegacyDatabase,
            "mootx01 install: estate posture refused: the legacy estate's database file is absent or empty, but a key is held for it. The legacy estate is left where it is and no new key is minted: restore the legacy database file before the estate is opened.",
        ),
        (
            "display",
            PlaintextRequestedOnNonPlaintextFile,
            "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.",
        ),
        (
            "display",
            EncryptedRequestedOnPlaintextFile,
            "the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
        (
            "mounts",
            PlaintextRequestedOnNonPlaintextFile,
            "estate encryption posture unavailable: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.",
        ),
        (
            "mounts",
            EncryptedRequestedOnPlaintextFile,
            "estate encryption posture unavailable: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
    ];
    for (site, mismatch, expected) in rows {
        let line = match site {
            "serve" => EstateOpenError::PostureMismatch(mismatch).served_line(),
            "mounts" => EstateOpenError::PostureMismatch(mismatch).mount_reason(),
            "display" => mismatch.to_string(),
            command => refusal_line(command, &mismatch),
        };
        assert_eq!(line, expected, "{site}: {mismatch:?}");
    }
}
