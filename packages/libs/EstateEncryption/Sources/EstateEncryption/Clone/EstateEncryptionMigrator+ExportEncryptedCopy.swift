// Over 150 lines: it holds one function the conversion moves whole, without splitting it.

import Foundation
import SQLCipher

extension EstateEncryptionMigrator {
    /// Clone the plaintext estate at `source` into a NEW encrypted database
    /// at `destination`, keyed with `key`, via `sqlcipher_export()`.
    ///
    /// The checks run in this order, and the first one that fails ends the call:
    /// 1. The source must be an existing plaintext database. Otherwise the call
    ///    throws `sourceNotPlaintext`.
    /// 2. The key must be `installKeyByteCount` (32) bytes. Otherwise the call
    ///    throws `sqlite(step: "keying")` with the same fixed malformed-key detail
    ///    `openRaw` gives. This is not a `PRAGMA key` execution failure, whose detail
    ///    carries result codes. Neither error carries key bytes.
    /// 3. The destination path, read with `path(percentEncoded: false)`, must be
    ///    non-empty and hold no NUL. Otherwise the call throws
    ///    `sqlite(step: "attach")` with the detail
    ///    `unrecognized token: "<literal>"`. The literal is a single quote, then
    ///    the path up to the first NUL with each single quote doubled; an empty
    ///    path gives a lone quote. That is the text Rust gives for the same path
    ///    (its ATTACH error for a NUL, its step 3 refusal for an empty path).
    ///    Swift does not run ATTACH for either case, because `ATTACH ''` opens a
    ///    private temporary database (SPEC § 5.1).
    /// 4. The destination must not name the source file or one of its `-wal`,
    ///    `-shm` or `-journal` siblings (the source family). It is refused when
    ///    it shares a device and inode with the source after symbolic links are
    ///    followed, or when its resolved path is the source's resolved path or
    ///    that path with a sibling suffix. The sibling names are compared whether
    ///    or not the siblings exist. Otherwise the call throws
    ///    `sqlite(step: "attach")` with "the destination is the source database".
    /// 5. Nothing may be at the destination path or at its `-wal`, `-shm` or
    ///    `-journal` sibling. The check does not follow links, so a dangling
    ///    symbolic link counts. Something there throws `sqlite(step: "attach")`
    ///    with "the destination already exists". A check that fails for any
    ///    reason other than the path being absent throws the same step with
    ///    "the destination could not be checked", because the call cannot tell
    ///    whether the path is free.
    /// 6. The source is opened read-write. A failure here throws before anything
    ///    is created.
    /// 7. The destination is created exclusively (`O_CREAT | O_EXCL`), so a file
    ///    that appears after step 5 is refused rather than written over. Losing
    ///    that race throws the "already exists" refusal. Any other create failure
    ///    throws `sqlite(step: "attach")` with "the destination could not be
    ///    created". Right after the create, the new file's device and inode are
    ///    compared with the source's and those of its `-wal`, `-shm` and
    ///    `-journal` (links followed). A match means the destination spelled a
    ///    source file in a way step 4 could not see, such as a case variant of an
    ///    absent `-wal` on a case-insensitive volume. The file just created is
    ///    removed and the call throws "the destination is the source database";
    ///    the check failing to run throws "the destination could not be checked".
    ///    The call then records which of `-wal`, `-shm` and `-journal` are
    ///    absent.
    /// 8. The source is checkpointed, then ATTACH keys the empty file step 7
    ///    created. Immediately after ATTACH, `requireCipherActive` checks schema
    ///    `encrypted`, before any other statement or write to it. A keying that
    ///    leaves no codec, including SQLCipher's failed first initialisation,
    ///    is refused with `cipherInactive`. Only then do `sqlcipher_export()`
    ///    and the ROWID PASS run, followed by DETACH. The ROWID PASS rewrites the
    ///    keyless, index-less tables whose rowids
    ///    `sqlcipher_export()` would renumber, so the copy keeps the source's
    ///    rowids. It also checks each rewritten table against the source, and a
    ///    mismatch fails the export at step `rowid`. A failure in it takes the
    ///    same route as a failed export.
    /// 9. If step 8 fails, the call removes what step 7 created: the destination
    ///    file, and each of `-wal`, `-shm` and `-journal` that was absent at
    ///    step 7. Nothing else is unlinked.
    ///
    /// Steps 1 through 5 run before the source is opened and create nothing, so
    /// a refusal there leaves the filesystem exactly as it was. The version and
    /// cipher check (`checkLinkedEngine`) runs before step 1, as the first statement,
    /// so its refusals (`sqliteVersionBelowFloor`, `cipherNotLinked`) leave the
    /// filesystem as it was too.
    ///
    /// The source is opened read-write (sqlite requires it for the WAL
    /// checkpoint). Its logical content is unchanged, but the checkpoint folds
    /// the WAL into the main file and truncates the WAL, so the file's bytes do
    /// change.
    public static func exportEncryptedCopy(from source: URL, to destination: URL, key: Data) throws {
        try checkLinkedEngine()
        // Refuse anything that is not a readable plaintext database. The
        // caller already checked; check again here because this function is
        // public and the cost of migrating garbage is unbounded.
        guard detectEstateFileState(at: source) == .plaintext else {
            throw MigrationError.sourceNotPlaintext(path: source.path)
        }
        // Step 2. Build the key literal before the destination is examined and
        // before anything is opened or created, so a key that is not 32 raw
        // bytes is refused first. The ATTACH below splices this value. It comes
        // from the same `rawKeyLiteral(forKeyHex:)` that `openRaw` uses for
        // `PRAGMA key`, so both malformed-key refusals use step `keying` with
        // fixed detail, not the result-code detail of a failed `PRAGMA key`.
        // Neither error carries key text. Hex of 32 bytes is 64 ASCII digits;
        // hex of any other byte count is not, so exactly the keys of the wrong
        // length are refused.
        let keyLiteral = try rawKeyLiteral(forKeyHex: keyHex(key))

        // Every destination check below, and the ATTACH, the create and the
        // cleanup, use this one string. Foundation's `path` is not used, so the
        // guard and the file the ATTACH writes can never name different files.
        let destinationPath = destination.path(percentEncoded: false)

        // Step 3. A NUL truncates the path that SQLite sees, and an empty path
        // is not a file: `ATTACH ''` opens a private temporary database and the
        // export would report a copy that was never written. Both are refused
        // here, before anything is opened or created. The detail is the text
        // SQLite reports for the same literal: `unrecognized token: "<literal>"`,
        // the string literal cut at the NUL with its single quotes doubled. An
        // empty path has nothing before any NUL, so its literal is a lone quote.
        // The key literal above never reaches this error (SPEC § 5.1, § 12).
        if destinationPath.isEmpty || destinationPath.contains("\u{0}") {
            // Cut and quote scalar by scalar, not by Character: a Prepend
            // character (U+0600) joins the closing quote into one Character, so
            // trimming `sqlQuoted(cut)` would drop it with the quote.
            var cut = String.UnicodeScalarView()
            for scalar in destinationPath.unicodeScalars {
                if scalar.value == 0 { break }
                cut.append(scalar)
            }
            let literal = "'" + doublingEvery(Unicode.Scalar(0x27), in: String(cut))
            throw sqliteError(step: "attach", detail: "unrecognized token: \"\(literal)\"")
        }

        // Step 4. The destination must not be the source file or one of its
        // `-wal`, `-shm` or `-journal` siblings. The sibling names are compared
        // by resolved path, built from the resolved source, so a sibling that
        // does not exist yet is still caught. A checkpointed WAL source has no
        // sibling on disk, and naming one would let the export write into or
        // unlink the source's live WAL or shm. Hard and symbolic links are caught
        // by the device and inode check.
        var sourceInfo = stat()
        var destinationInfo = stat()
        let sharesInode =
            stat(source.path, &sourceInfo) == 0
            && stat(destinationPath, &destinationInfo) == 0
            && sourceInfo.st_dev == destinationInfo.st_dev
            && sourceInfo.st_ino == destinationInfo.st_ino
        if sharesInode || namesSourceFamily(source: source.path, destination: destinationPath) {
            throw sqliteError(step: "attach", detail: "the destination is the source database")
        }

        // Step 5. Anything at the destination path, or at one of its siblings,
        // refuses the call, whatever it is: a file of any content, a directory, a
        // link, even a dangling one. A stale `-wal` or `-journal` must refuse too,
        // because ATTACH on a zero-length destination opens it as an empty
        // database and SQLite then deletes the sibling. A lstat that fails for a
        // reason other than ENOENT is `.unknown`, and that refuses as well: the
        // call cannot prove the path is free. This runs before the source is
        // opened, so the refusal creates nothing.
        for suffix in ["", "-wal", "-shm", "-journal"] {
            switch entryState(atPath: destinationPath + suffix) {
            case .absent:
                continue
            case .present:
                throw sqliteError(step: "attach", detail: "the destination already exists")
            case .unknown:
                throw sqliteError(step: "attach", detail: "the destination could not be checked")
            }
        }

        // Step 6. Open the source. A failure here throws before anything is
        // created, so there is nothing to clean up.
        let db = try openRaw(path: source.path)
        defer { sqlite3_close_v2(db) }

        // Step 7. Create the destination exclusively. `O_EXCL` refuses a file
        // that appeared after step 5, and `O_NOFOLLOW` refuses a link at the
        // last path component, so a create can never write through to another
        // file. The mode 0o644 matches the Rust port's `create_new` with
        // `mode(0o644)`. The file is closed at once: ATTACH opens it by path,
        // and SQLite reads an empty file as an empty database.
        //
        // The just-created file is then compared by device and inode with the
        // source and its `-wal`, `-shm` and `-journal`, links followed. Step 4
        // compares spellings, and on a case-insensitive volume a case variant of
        // an ABSENT sibling (`S-WAL` for `s-wal`) is a different spelling that
        // names the same file once created. Identity is the one test the
        // filesystem answers for itself. A match removes the file this call just
        // created and refuses. The file is empty and was this call's to create,
        // so removing it loses nothing, unless another process opened the
        // source's `-wal` or `-journal` in the window between the create and the
        // unlink and adopted the empty file: SQLite opens those with O_CREAT, so
        // it could. That is the race the step-9 unlinks accept: another process
        // acting between the create and the unlink.
        let fd = open(destinationPath, O_CREAT | O_EXCL | O_WRONLY | O_NOFOLLOW, 0o644)
        guard fd >= 0 else {
            if errno == EEXIST {
                throw sqliteError(step: "attach", detail: "the destination already exists")
            }
            throw sqliteError(step: "attach", detail: "the destination could not be created")
        }
        let isSourceFamily = createdFileIsSourceFamily(source: source.path, descriptor: fd)
        // The close result is deliberately not observed: the file is empty and no
        // bytes were written through this descriptor, so close(2) has no deferred
        // write error to report. The Rust port does the same.
        _ = close(fd)
        switch isSourceFamily {
        case .some(false):
            break
        case .some(true):
            _ = unlink(destinationPath)
            throw sqliteError(step: "attach", detail: "the destination is the source database")
        case .none:
            _ = unlink(destinationPath)
            throw sqliteError(step: "attach", detail: "the destination could not be checked")
        }
        // Recorded right after the exclusive create. A sibling that is present
        // now, or whose state cannot be read, is not recorded as absent. It may
        // belong to some other writer, so step 9 never removes it.
        let walWasAbsent = entryState(atPath: destinationPath + "-wal") == .absent
        let shmWasAbsent = entryState(atPath: destinationPath + "-shm") == .absent
        let journalWasAbsent = entryState(atPath: destinationPath + "-journal") == .absent

        do {
            // Step 8. Fold the WAL into the main file first so the plaintext
            // original that later goes to the Trash is self-contained, and so no
            // sibling files carry rows the main file lacks.
            try exec(db, sql: "PRAGMA wal_checkpoint(TRUNCATE);", step: "checkpoint")
            // ATTACH opens the file step 7 created and sets its key. Check the
            // codec immediately, before any other statement or write to encrypted:
            // SQLCipher's failed first initialisation can leave no codec. Only an
            // active codec permits sqlcipher_export to copy the tables, indexes and
            // triggers. It renumbers keyless, index-less rows, so the ROWID PASS
            // runs after it. A codec refusal uses the same step-9 cleanup.
            try exec(
                db,
                sql: "ATTACH \(sqlQuoted(destinationPath)) AS encrypted KEY \(keyLiteral);",
                step: "attach")
            try requireCipherActive(db, schema: "encrypted")
            try exec(db, sql: "SELECT sqlcipher_export('encrypted');", step: "export")
            // Still on the connection that ran the export, with the copy attached.
            try runRowidPass(db)
            try exec(db, sql: "DETACH encrypted;", step: "detach")
        } catch {
            // Step 9. No partial ciphertext may outlive a failed export, and no
            // file this call did not create is touched. The destination was
            // created above, so it goes. A sibling goes only if it was absent
            // right after that create; one that existed then is left as it was.
            // The unlinks are by path, which is racy only against a process that
            // already has write access to the directory. That risk is accepted.
            _ = unlink(destinationPath)
            if walWasAbsent { _ = unlink(destinationPath + "-wal") }
            if shmWasAbsent { _ = unlink(destinationPath + "-shm") }
            if journalWasAbsent { _ = unlink(destinationPath + "-journal") }
            throw error
        }
    }
}
