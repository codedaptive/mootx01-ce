import SQLCipher

extension EstateEncryptionMigrator {
    /// Open a raw sqlite3 connection.
    ///
    /// CREATE is included because ATTACHed databases inherit the main
    /// connection's open flags, and the export's ATTACH must be able to
    /// create the encrypted destination. The hazard CREATE would normally
    /// carry — silently minting an empty database over a missing estate —
    /// is closed by the caller. `exportEncryptedCopy`, which `migrate` calls,
    /// classifies the source with `detectEstateFileState` first and refuses
    /// anything that is not an existing readable plaintext database. The other
    /// helpers do not classify, so a caller using them outside `migrate`
    /// classifies first (SPEC § 7).
    ///
    /// A `keyHex` that is not a 32-byte raw key is refused before the open. The
    /// literal is built by `rawKeyLiteral(forKeyHex:)` first, so a refusal throws
    /// `sqlite` with step `keying` and the fixed detail
    /// `the key is not a 32-byte raw key`, creates nothing at `path`, and runs no
    /// SQL. The `PRAGMA key` statement then splices only that checked literal,
    /// never the caller's text, so text that is not hex cannot close the quoted
    /// literal and carry SQL (SPEC § 12). A `PRAGMA key` failure reports SQLite's
    /// message and primary/extended result codes, never the key or SQL. Immediately
    /// after keying, `requireCipherActive` refuses a keying that leaves no codec,
    /// including SQLCipher's failed first initialisation, before any other
    /// statement or write. Either failure closes the connection before throwing.
    ///
    /// The open goes through `sqliteOpenV2`. A refusal there (`sqliteInitializeFailed`), made when
    /// SQLite did not initialise in this process, propagates unchanged before any file is created.
    /// It is not wrapped as `sqlite(step: "open")`.
    public static func openRaw(path: String, keyHex: String? = nil) throws -> OpaquePointer {
        let keyLiteral = try keyHex.map(rawKeyLiteral(forKeyHex:))
        var handle: OpaquePointer?
        let rc = try sqliteOpenV2(
            path, &handle,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX, nil)
        guard rc == SQLITE_OK, let db = handle else {
            let detail = handle.map { String(cString: sqlite3_errmsg($0)) } ?? "open failed (rc \(rc))"
            sqlite3_close(handle)
            throw sqliteError(step: "open", detail: detail)
        }
        if let keyLiteral {
            // Key with raw 32 bytes, no passphrase KDF. `keyLiteral` comes from
            // `rawKeyLiteral(forKeyHex:)`, so caller text cannot close it early.
            // Capture SQLite's message and result codes before closing on failure;
            // neither the key nor SQL is reported. A successful key statement is
            // followed immediately by the codec check, before any other statement
            // or write: SQLCipher's failed first initialisation can leave no codec.
            if sqlite3_exec(db, "PRAGMA key = \(keyLiteral);", nil, nil, nil) != SQLITE_OK {
                let extended = sqlite3_extended_errcode(db)
                let detail = "\(String(cString: sqlite3_errmsg(db))); rc=\(extended & 0xff) extended=\(extended)"
                sqlite3_close_v2(db)
                throw sqliteError(step: "keying", detail: detail)
            }
            do {
                try requireCipherActive(db, schema: "main")
            } catch {
                sqlite3_close_v2(db)
                throw error
            }
        }
        return db
    }
}
