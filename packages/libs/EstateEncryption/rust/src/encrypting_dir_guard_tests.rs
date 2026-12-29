// codechi:test zut
//! The directory guard's refusal text (contract vector T4, shared with the Swift port):
//! the Display of `MigrationError::EncryptingPathIsDirectory` for a fixed path, which
//! touches no file. The rest of the guard's vectors (T1 to T11, W1 to W3, the R-243
//! cases and T4's `migrate` half) plant real files and estates and are in the
//! integration group, in tests/integration/encrypting_dir_guard_tests.rs.

use super::*;

/// T4. The refusal's Display text is pinned for a fixed path: byte-exact, one line, the
/// path once. The error `migrate` returns for a directory at `<estate>.encrypting` is
/// pinned by `t04_migrate_returns_the_pinned_refusal` in
/// tests/integration/encrypting_dir_guard_tests.rs.
#[test]
fn t04_refusal_message_is_pinned_verbatim() {
    let path = "/tmp/x/estate.sqlite.encrypting";
    let error = MigrationError::EncryptingPathIsDirectory { path: path.into() };
    let message = error.to_string();

    assert_eq!(
        message,
        format!(
            "refusing to migrate: {path} is a directory, not a leftover encryption copy. \
             MOOTx01 never deletes a directory there. Nothing was changed. Move it aside, \
             then start again."
        ),
        "the message must be the pinned line with the path interpolated"
    );
    assert!(!message.contains('\n'), "the message must be one line");
    assert_eq!(
        message.matches(path).count(),
        1,
        "the path must appear exactly once: {message}"
    );
}
