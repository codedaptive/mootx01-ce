extension EstateEncryptionMigrator.MigrationError {
    public var description: String {
        switch self {
        case let .sourceNotPlaintext(path):
            return "refusing to migrate \(path): it is not a readable plaintext SQLite database"
        case let .sqlite(step, detail):
            return "estate encryption \(step) failed: \(detail)"
        case let .verificationFailed(source, copy):
            return """
                the encrypted copy does not match the original and has been \
                deleted; the original estate is untouched. original: \(source) \
                copy: \(copy)
                """
        case let .swapFailed(detail):
            return "estate swap failed — the original plaintext estate is still in place: \(detail)"
        case let .installKeyMalformed(path, count):
            return "install key at \(path) is \(count) bytes, expected \(EstateEncryptionMigrator.installKeyByteCount)"
        case let .installKeyUnavailable(path, detail):
            return "install key at \(path) is unavailable: \(detail)"
        case let .installKeyPathOccupied(path, kind):
            return """
                install key path \(path) is occupied (\(kind)), not a key file. \
                MOOTx01 never deletes, replaces or follows what is there: move it \
                aside, then start again.
                """
        case let .installKeyUnrecoverable(path, backup, detail):
            // The R-12 K-7 fix-it text: only the interpolated paths and detail vary.
            return """
                the estate key at \(path) cannot be read and no usable backup was \
                found at \(backup) (\(detail)). MOOTx01 will not make a new key: \
                a new key cannot open estates encrypted with the old one. Restore \
                db.key (32 bytes, owner-only) to \(path) from your own copy, or \
                restore the backup to \(backup), then start again.
                """
        case let .installKeyBackupMismatch(path, backup):
            return """
                the install key at \(path) differs from its backup at \(backup); \
                nothing was changed. Keep the copy that opens your estates, move \
                the other aside, then start again.
                """
        case let .installKeyExists(path):
            return "an install key already exists at \(path); MOOTx01 never replaces an existing key"
        case let .installKeyDirectoryInUse(path, entry):
            return """
                install key at \(path) was not removed: its directory still holds \(entry). \
                Nothing was changed. Remove the estate's files first, then remove the key.
                """
        case let .installKeyMissingForEncryptedEstate(path, backup, estate):
            // The R-78 fix-it text. It is one line: the backslashes join the
            // source lines without a newline.
            return """
                the estate key at \(path) and its backup at \(backup) are both \
                missing, and \(estate) in the same directory is an encrypted estate. \
                MOOTx01 will not make a new key: a new key cannot open estates \
                encrypted with the old one. Nothing was written. Restore db.key \
                (32 bytes, owner-only) to \(path) from your own copy, or restore the \
                backup to \(backup), then start again.
                """
        case let .preEncryptionOrphan(recovery):
            // The R-93 fix-it text. It is one line: the backslashes join the
            // source lines without a newline.
            return """
                the estate file is missing and \(recovery) holds the estate as it \
                was before encryption. MOOTx01 will not create a new estate in its \
                place. Nothing was written. Rename \(recovery) back to the estate's \
                own name, without the .pre-encryption suffix, then start again.
                """
        case let .encryptingPathIsDirectory(path):
            // The encrypting-path guard text. It is one line: the backslashes join
            // the source lines without a newline.
            return """
                refusing to migrate: \(path) is a directory, not a leftover encryption \
                copy. MOOTx01 never deletes a directory there. Nothing was changed. \
                Move it aside, then start again.
                """
        case let .sqliteVersionBelowFloor(linked, floor):
            // The message is one line. Both numbers are integers, so nothing in it
            // needs escaping.
            return "the linked SQLite is \(EstateEncryptionMigrator.dottedVersion(linked)) (\(linked)), below \(EstateEncryptionMigrator.dottedVersion(floor)) (\(floor)), the lowest version this build supports; nothing was read or written"
        case .cipherNotLinked:
            // The message is one line. It names the consequence: a build without a
            // cipher would write the estate as plaintext.
            return "the linked SQLite has no cipher: PRAGMA cipher_version returned nothing, so an estate written now would be plaintext; nothing was read or written"
        case let .cipherInactive(schema):
            return "the cipher is not active on schema \(EstateEncryptionMigrator.escapedForDisplay(schema)) after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write"
        case let .sqliteInitializeFailed(rc):
            return "SQLite failed to initialise in this process (rc=\(rc)); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened"
        }
    }
}
