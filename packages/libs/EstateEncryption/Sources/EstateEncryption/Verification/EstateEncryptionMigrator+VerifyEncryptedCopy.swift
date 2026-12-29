import Foundation

extension EstateEncryptionMigrator {
    /// Verification gate: compare the plaintext original against the encrypted
    /// copy. The original is never touched by this function. The gate is the only
    /// thing standing between an unfaithful copy and the plaintext original going
    /// to the Trash.
    ///
    /// The gate is four layers, run in this order; the first failure stops it. A
    /// read that cannot complete throws `.sqlite`. A difference throws
    /// `.verificationFailed`.
    ///   1. `PRAGMA integrity_check` on the encrypted copy: structural soundness
    ///      of every page, which row counts cannot see. Fails unless the result
    ///      is exactly `ok`.
    ///   2. Schema objects: every index, trigger and view in each database, listed
    ///      as `type:name` in `ORDER BY type, name` order and compared byte for
    ///      byte, before any row is counted. Internal `sqlite_` objects are
    ///      skipped. A dropped index keeps every row, so layers 3 and 4 cannot see
    ///      it.
    ///   3. Every user table in each database, by name, with TOTAL rows each,
    ///      tombstoned rows included. Catches dropped tables, gained tables, and
    ///      row loss anywhere in the estate (audit history, diary, erasure ledger,
    ///      snapshots), not just the four headline tables.
    ///   4. The four headline counts. A mismatch throws `.verificationFailed`, and
    ///      a count that cannot be read throws `.sqlite`. The counts returned are
    ///      the copy's, for display and logging.
    ///
    /// Every layer deletes the copy on any failure, layer 4 included. The headline
    /// counts gate the swap as well, so a copy that could not be counted is
    /// condemned in the same way as one with a wrong count.
    ///
    /// `checkLinkedEngine` runs first and outside the catch below. A linked SQLite below
    /// `sqliteVersionFloor`, or one with no cipher, throws before any layer reads
    /// anything, so an existing copy at `encryptedCopy` is left in place, byte for byte.
    ///
    /// Names in the failure text are quoted and escaped for display (R-67): each
    /// schema entry, and each table name in the count description.
    public static func verifyEncryptedCopy(
        original: URL, encryptedCopy: URL, key: Data
    ) throws -> VerificationCounts {
        try checkLinkedEngine()
        do {
            try assertIntegrity(atPath: encryptedCopy.path, keyHex: keyHex(key))
            // Indexes and triggers first: a dropped index is invisible to every
            // row-count comparison below it.
            let sourceSchema = try schemaObjects(atPath: original.path)
            let copySchema = try schemaObjects(atPath: encryptedCopy.path, keyHex: keyHex(key))
            // Compared as bytes: `String ==` would treat two canonically
            // equivalent spellings of a name as the same object.
            let sourceBytes = sourceSchema.map { Array($0.utf8) }
            let copyBytes = copySchema.map { Array($0.utf8) }
            guard sourceBytes == copyBytes else {
                // Source order is kept; each entry is quoted and escaped as it is
                // listed (R-67), so a space or `=` in a name cannot pose as a
                // second entry.
                let missing = sourceSchema.filter { !copyBytes.contains(Array($0.utf8)) }
                    .map { quotedForDisplay($0) }
                let extra = copySchema.filter { !sourceBytes.contains(Array($0.utf8)) }
                    .map { quotedForDisplay($0) }
                throw MigrationError.verificationFailed(
                    source: "\(sourceSchema.count) schema objects"
                        + (missing.isEmpty ? "" : "; missing from copy: " + missing.joined(separator: " ")),
                    copy: "\(copySchema.count) schema objects"
                        + (extra.isEmpty ? "" : "; not in source: " + extra.joined(separator: " ")))
            }
            let sourceTables = try allTableCounts(atPath: original.path)
            let copyTables = try allTableCounts(atPath: encryptedCopy.path, keyHex: keyHex(key))
            guard sourceTables == copyTables else {
                throw MigrationError.verificationFailed(
                    source: tableCountsDescription(sourceTables, versus: copyTables),
                    copy: tableCountsDescription(copyTables, versus: sourceTables))
            }
            // Layer 4 runs inside the catch below, so a headline count that cannot be
            // read deletes the copy the same way a count mismatch does.
            let source = try verificationCounts(atPath: original.path)
            let copy = try verificationCounts(atPath: encryptedCopy.path, keyHex: keyHex(key))
            guard source == copy else {
                throw MigrationError.verificationFailed(
                    source: "\(source)", copy: "\(copy)")
            }
            return copy
        } catch {
            // Any failed layer, the headline counts included, condemns the copy: never
            // leave a ciphertext file that failed verification where a retry could adopt it.
            removeDatabase(at: encryptedCopy)
            throw error
        }
    }
}
