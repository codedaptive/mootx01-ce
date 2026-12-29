//! What the pre-encryption orphan vectors share: the canonical and aside names, the
//! plaintext aside bytes, and the check that a result is the refusal naming the aside.

use crate::*;
use std::path::{Path, PathBuf};

/// The canonical estate file name every case uses.
pub(super) const CANONICAL: &str = "estate.sqlite";

/// The suffix that names the aside copy of the estate (R-93, Behaviour 2).
pub(super) const ASIDE_SUFFIX: &str = ".pre-encryption";

/// The 16-byte plaintext SQLite header followed by a few bytes. The aside holds the
/// estate as it was before encryption, so it begins with this header.
pub(super) const PLAINTEXT_ASIDE: &[u8] = b"SQLite format 3\0\x10\x00\x01\x01";

/// The canonical estate path inside `dir`. The check is called with this path.
pub(super) fn canonical_path(dir: &Path) -> PathBuf {
    dir.join(CANONICAL)
}

/// The aside path inside `dir`: the canonical file name with the suffix appended
/// (`estate.sqlite.pre-encryption`).
pub(super) fn aside_path(dir: &Path) -> PathBuf {
    dir.join(format!("{CANONICAL}{ASIDE_SUFFIX}"))
}

/// Writes `bytes` to `path`, failing the test if the write fails.
pub(super) fn write_file(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("write the fixture");
}

/// The recovery text a refusal for `aside` must carry: `Path::display` of the aside
/// path, unescaped (R-93, Behaviour 2).
pub(super) fn recovery_text(aside: &Path) -> String {
    aside.display().to_string()
}

/// Fails the test unless `result` is the refusal whose recovery names `aside`.
pub(super) fn assert_refused_naming(result: MigrationResult<()>, aside: &Path) {
    let expected = recovery_text(aside);
    match result {
        Err(MigrationError::PreEncryptionOrphan { recovery }) => {
            assert_eq!(recovery, expected, "the refusal must name the aside file");
        }
        other => panic!("expected PreEncryptionOrphan naming {expected:?}, got {other:?}"),
    }
}
