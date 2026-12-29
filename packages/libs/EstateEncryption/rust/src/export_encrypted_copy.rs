//! Clones a plaintext estate into a new encrypted database.
// One item over 150 lines: it cannot be split without a logic change.

use crate::{EstateFileState, MigrationError, MigrationResult, check_linked_engine, create_destination, detect_estate_file_state, exec, is_present, is_source_file, key_hex, open_raw, raw_key_literal, remove_created_destination, require_cipher_active, restore_source_rowids, sibling, sql_quoted, sqlite_error};
use std::path::Path;

/// Clone the plaintext estate at `source` into a NEW encrypted database at
/// `destination`, keyed with `key`, via `sqlcipher_export()`.
///
/// `sqlcipher_export()` renumbers the rows of a table that has no index and no
/// INTEGER PRIMARY KEY. The ROWID PASS (step 8, `restore_source_rowids`) writes
/// those tables back with the source's rowids, so a `DELETE` gap in the source is
/// the same gap in the copy (R-76).
///
/// The destination family must be empty: `destination`, `destination-wal`,
/// `destination-shm` and `destination-journal` must all be absent. The call
/// creates the destination itself, exclusively, at step 7. If step 8 fails, the
/// call removes what step 7 created, and nothing else: a file that was there
/// before the call is never removed. The source's WAL is checkpointed at step 8,
/// before the ATTACH, so the original is self-contained; its logical content is
/// unchanged, though the checkpoint writes the WAL frames into its file.
///
/// Step 0 is the engine gate, which runs before anything else: the linked SQLite must
/// be at or above `SQLITE_VERSION_FLOOR` (`SqliteVersionBelowFloor`) and must have a
/// cipher (`CipherNotLinked`). Steps 1 to 9 are numbered as in SPEC § 5.1. The first
/// failing check ends the call:
///
/// 0. The linked engine is checked (`check_linked_engine`). A refusal here touches
///    nothing: it runs before the source is classified or any file is opened.
/// 1. `source` must classify as plaintext (`SourceNotPlaintext` otherwise).
/// 2. `key` must be `INSTALL_KEY_BYTE_COUNT` bytes, refused with the same fixed
///    raw-key `keying` error `open_raw` gives (`raw_key_literal`). Keying at step 8
///    must also leave an active codec; a successful ATTACH alone does not prove it.
/// 3. `destination` is refused with an `attach` error if it is not valid UTF-8
///    (its name cannot be spelled in the ATTACH without changing it), then if it
///    is empty, with the error SQLite gives for an unterminated literal. An
///    empty name would ATTACH a private temporary database and report a copy
///    that was never written. Swift refuses an empty path with the same text.
/// 4. `destination` is refused with `the destination is the source database` if
///    it names the same file as `source`, or one of the source's siblings
///    (`source-wal`, `source-shm`, `source-journal`). Two tests decide it, both
///    before anything is created. The path test compares the resolved
///    destination with the resolved source and with that path plus each sibling
///    suffix. The sibling names are compared whether or not the siblings exist,
///    so a destination naming the source's `-wal` is refused before SQLite could
///    open it. The identity test runs on unix only: the device and inode of the
///    destination are compared with those of `source` alone, after following
///    symlinks. The siblings get no identity test here. Together the two cover
///    the identical path, a symlink to the source, a hard link to it, and a
///    relative spelling of any of those. A destination that names a sibling under
///    a spelling the path test does not match is not refused at this step. If
///    that name exists, step 5 refuses it as `the destination already exists`. If
///    it does not, the identity check at step 7 refuses it after the create. A
///    destination that resolves to nothing
///    is not the source.
/// 5. Each member of the destination family is checked without following
///    symlinks. Anything at any of the four paths (a file of any content, a
///    directory, a dangling symlink, a FIFO) is refused with `the destination
///    already exists`. A path that cannot be checked, for example one under a
///    regular file, is refused with `the destination could not be checked`.
///    Only `NotFound` counts as absent, and `InvalidInput` only for a path that
///    contains a NUL.
/// 6. The source is opened without a key. A failure here returns before anything
///    is created.
/// 7. The destination is created exclusively (`O_CREAT | O_EXCL`). A file that
///    appeared since step 5 is refused as in step 5. Any other create failure is
///    refused with `the destination could not be created`. Right after the
///    create, on unix, the new file's device and inode are compared with the
///    source's and those of its `-wal`, `-shm` and `-journal` (links followed).
///    A match means the destination spelled a source file in a way step 4 could
///    not see, such as a case variant of an absent `-wal` on a case-insensitive
///    volume. The file just created is removed (it is this call's own and empty)
///    and the call is refused with `the destination is the source database`;
///    the identity check failing to run is refused with `the destination could
///    not be checked`. Which of `-wal`, `-shm` and `-journal` are absent is
///    recorded after that.
/// 8. The source's WAL is checkpointed, the destination is ATTACHed with the key
///    (onto the empty file step 7 created, which SQLite reads as an empty
///    database), and `require_cipher_active` immediately checks `encrypted`.
///    A successful keying that left no codec (SQLCipher's failed first
///    initialization) is refused before any write to the copy. Only then does
///    `sqlcipher_export` copy the source
///    into it; the ROWID PASS (`restore_source_rowids`) writes the keyless,
///    index-less tables back with their source rowids and checks each one against
///    the source, and it is DETACHed. A rewritten table that differs from its
///    source fails the export at step `rowid`.
/// 9. If step 8 fails, the destination is removed only if step 7 created it, and
///    each of `-wal`, `-shm` and `-journal` only if it was absent at step 7.
///
/// Refusals at steps 1 to 5 happen before any SQLite connection is opened, so
/// they leave the source and the destination directory exactly as they were. A
/// refusal at step 6 or 7 also creates nothing. The detail of the fixed-text
/// refusals (steps 4, 5 and 7) carries neither a key byte nor a path.
pub fn export_encrypted_copy(
    source: &Path,
    destination: &Path,
    key: &[u8],
) -> MigrationResult<()> {
    // Step 0. The engine gate is the first statement: a linked SQLite that is too old
    // or has no cipher is refused before the source is read or the destination named.
    check_linked_engine()?;
    // Step 1. Refuse anything that is not a readable plaintext database — public
    // entry point, so the gate runs here too, not just in the caller.
    if detect_estate_file_state(source) != EstateFileState::Plaintext {
        return Err(MigrationError::SourceNotPlaintext {
            path: source.display().to_string(),
        });
    }
    // Step 2. The key is checked before the destination, so a wrong-length key
    // gets the keying error whatever the destination is. `raw_key_literal` is the
    // helper `open_raw` uses, so the refusal is literally the same.
    let key_literal = raw_key_literal(&key_hex(key))?;
    // Step 3, first refusal. Refused before step 9 can remove anything, and
    // before step 8 runs. `display()` would spell a bad byte as U+FFFD and
    // ATTACH would create a different file beside the estate.
    let destination_text = destination
        .to_str()
        .ok_or_else(|| sqlite_error("attach", "the destination path is not valid UTF-8"))?;
    // Step 3, second refusal. An empty name is not a file. `ATTACH ''`
    // succeeds by opening a private temporary database, so the export would
    // report a copy that was never written. The Swift port refuses it with the
    // text SQLite gives for an unterminated literal: its ATTACH literal is a
    // lone quote.
    if destination_text.is_empty() {
        return Err(sqlite_error("attach", "unrecognized token: \"'\""));
    }

    // Step 4. A destination that names the source, or one of its siblings, is
    // refused before the source is opened and before anything is created. Step 5
    // would refuse the source itself, but with the wrong cause: the source
    // exists, and it is not a new file. An absent sibling named by its exact path
    // passes step 5, so step 4 is what refuses it. An absent sibling named under
    // another spelling passes step 4 as well, and the identity check after the
    // create at step 7 refuses it.
    if is_source_file(source, destination) {
        return Err(sqlite_error(
            "attach",
            "the destination is the source database",
        ));
    }
    // Step 5. Refuse anything already in the destination family. `is_present`
    // does not follow links, so a dangling symlink counts as present, and a
    // create at step 7 can then never take over an existing file. The siblings
    // are checked too: opening a zero-length file, SQLite deletes a `-wal` or
    // `-journal` beside it, so a stale one must be refused, not carried into
    // the export.
    for suffix in ["", "-wal", "-shm", "-journal"] {
        if is_present(&sibling(destination, suffix))? {
            return Err(sqlite_error("attach", "the destination already exists"));
        }
    }

    // Step 6. Open the source. A failure here returns before anything is
    // created, so there is nothing to clean up.
    let conn = open_raw(source, None)?;

    // Step 7. Create the destination exclusively, so a file that appeared after
    // step 5 is refused rather than overwritten. A path with a NUL is not
    // created: the OS refuses it, and that refusal would read as a create
    // failure. Step 8's ATTACH reports SQLite's own message for such a path.
    // `create_destination` also refuses a new file that turns out to be a source
    // file, which no spelling comparison at step 4 can tell on a
    // case-insensitive volume.
    let created = if destination_text.contains('\0') {
        None
    } else {
        Some(create_destination(source, destination)?)
    };

    // Step 8. Checkpoint the source, then ATTACH, require an active cipher on
    // encrypted, export and DETACH. No write to the copy precedes the check.
    let result = (|| -> MigrationResult<()> {
        // Fold the WAL into the main file so no sibling carries rows the main
        // file lacks.
        exec(&conn, "PRAGMA wal_checkpoint(TRUNCATE);", "checkpoint")?;
        // ATTACH opens the file step 7 created and sets its key. SQLite reads
        // an empty file as an empty database, so the copy starts empty. The
        // immediate cipher-status check refuses keying that left no codec
        // (SQLCipher's failed first initialization), before any write.
        // Only an active cipher permits sqlcipher_export to copy every table,
        // index and trigger; it renumbers the rows of a keyless table with no
        // index. The ROWID PASS restores the source rowids (`restore_source_rowids`).
        // The attach SQL embeds key hex, so it runs through
        // `exec`, which reports SQLite's message and never the SQL. The key
        // follows the path, so a parse failure (an embedded NUL in the path
        // truncates the statement) stops in the path literal, before the key:
        // no key token reaches an error, by its input and not by filtering
        // (SPEC § 12, the ER-1 residual). An empty path never gets here: step 3
        // refuses it first.
        let attach_sql = format!(
            "ATTACH {} AS encrypted KEY {key_literal};",
            sql_quoted(destination_text)
        );
        exec(&conn, &attach_sql, "attach")?;
        require_cipher_active(&conn, "encrypted")?;
        exec(&conn, "SELECT sqlcipher_export('encrypted');", "export")?;
        restore_source_rowids(&conn)?;
        exec(&conn, "DETACH encrypted;", "detach")?;
        Ok(())
    })();

    // Step 9. A failed export removes only what step 7 created: the main file,
    // and each sibling that was absent then. Nothing is removed when step 7
    // created nothing, which is the NUL-path case.
    if let (Err(_), Some(created)) = (&result, created) {
        remove_created_destination(destination, created);
    }
    result
}
