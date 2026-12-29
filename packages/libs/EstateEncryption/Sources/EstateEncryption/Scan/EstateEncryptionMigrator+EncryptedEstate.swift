import Foundation

extension EstateEncryptionMigrator {
    /// The directory the R-78 scan lists for the key directory `directory`. The
    /// empty path is the current directory, as `.` is (AMBER 3): `opendir("")`
    /// fails with ENOENT, which the scan reads as "holds nothing".
    static func scanDirectory(_ directory: URL) -> URL {
        directory.path.isEmpty ? URL(fileURLWithPath: ".", isDirectory: true) : directory
    }

    /// The lowest direct entry in `directory`, by raw name bytes, that shows an
    /// encrypted estate, or nil (R-78, SPEC § 8.6 step 3). Two kinds of
    /// entry are evidence, and every other entry is skipped unread:
    ///
    /// - (a) `estate.json`, the estate manifest, when its top-level
    ///   `encryption` member is the string `"encrypted"`
    ///   (`manifestRecordsEncrypted`). A manifest that cannot be read throws
    ///   `installKeyUnavailable` rather than being taken as "not encrypted".
    /// - (b) an estate database, a name ending `.sqlite`, that
    ///   `detectEstateFileState(at:)` classifies `.ciphertext`. A subdirectory
    ///   reads `.absent` and an empty database `.empty`; neither blocks.
    ///
    /// Only direct entries are scanned: an estate in a subdirectory keeps its
    /// own `db.key` beside it. A directory that does not exist holds nothing,
    /// so the result is nil. Any other listing failure throws
    /// `installKeyUnavailable` naming `directory`, so a caller never proceeds on
    /// a directory it could not read.
    ///
    /// A refusal from `sqliteOpenV2`, made when SQLite did not initialise in this process
    /// (`sqliteInitializeFailed`), propagates unchanged out of the manifest check. It is not
    /// reported as `installKeyUnavailable`, because the manifest was never the cause.
    ///
    /// Always compiled, with no harness flag. It is public so that a caller
    /// built without `MOOTX01_HARNESS_KEYFILE` can refuse to mint a key over an
    /// encrypted estate by calling this scan, not by keeping a copy of it. It
    /// reads the estate manifest and the directory listing and holds no key
    /// material.
    public static func encryptedEstate(in directory: URL) throws -> String? {
        let base = scanDirectory(directory)
        guard let stream = opendir(base.path) else {
            let code = errno
            if code == ENOENT { return nil }
            throw MigrationError.installKeyUnavailable(
                path: directory.path,
                detail: "list the key directory: \(osErrorText(code: code))")
        }
        defer { closedir(stream) }
        let manifestName = Array(estateManifestName.utf8)
        var candidates: [[UInt8]] = []
        while true {
            errno = 0
            guard let entry = readdir(stream) else {
                let code = errno
                if code != 0 {
                    throw MigrationError.installKeyUnavailable(
                        path: directory.path,
                        detail: "list the key directory: \(osErrorText(code: code))")
                }
                break
            }
            let name: [UInt8] = withUnsafeBytes(of: entry.pointee.d_name) { raw in
                // `d_name` is NUL-terminated on every platform (`d_namlen`
                // is Darwin only).
                Array(raw.prefix(while: { $0 != 0 }))
            }
            // A name shorter than the suffix matches nothing: `suffix` then returns
            // the whole name, which compares unequal by length.
            if name == manifestName || name.suffix(estateDatabaseSuffix.count).elementsEqual(estateDatabaseSuffix) {
                candidates.append(name)
            }
        }
        // Compared as bytes: Swift `String <` is not byte order. Sorted so the
        // estate named is the lowest, whatever order the listing returned.
        for name in candidates.sorted(by: { $0.lexicographicallyPrecedes($1) }) {
            let url = entryURL(in: base, name: name)
            let blocks: Bool
            if name == manifestName {
                do {
                    blocks = try manifestRecordsEncrypted(url)
                } catch let failure as ManifestUnreadable {
                    throw MigrationError.installKeyUnavailable(path: directory.path, detail: failure.detail)
                }
            } else {
                blocks = detectEstateFileState(at: url) == .ciphertext
            }
            if blocks {
                // Reported in lossy UTF-8 for a name that is not valid UTF-8.
                return String(decoding: name, as: UTF8.self)
            }
        }
        return nil
    }

    /// The URL of a directory entry given by its raw name bytes. The path is
    /// built from bytes, not from a `String`, so a name that is not valid UTF-8
    /// reaches the classifier unchanged.
    private static func entryURL(in base: URL, name: [UInt8]) -> URL {
        let cPath = (Array(base.path.utf8) + [0x2F] + name + [0]).map { CChar(bitPattern: $0) }
        return cPath.withUnsafeBufferPointer { buffer in
            URL(fileURLWithFileSystemRepresentation: buffer.baseAddress!,
                isDirectory: false, relativeTo: nil)
        }
    }
}
