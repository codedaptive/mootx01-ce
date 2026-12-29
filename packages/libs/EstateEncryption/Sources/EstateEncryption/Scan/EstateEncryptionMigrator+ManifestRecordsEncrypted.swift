import Foundation
import SQLCipher

extension EstateEncryptionMigrator {
    /// Why an estate manifest could not be read: the `installKeyUnavailable`
    /// detail, the same text as the Rust port.
    struct ManifestUnreadable: Error {
        let detail: String
    }

    /// Whether the estate manifest at `url` records an encrypted estate: its
    /// top-level `encryption` member is the JSON string `"encrypted"`, exactly.
    /// Content that is not UTF-8, not valid JSON, or has that member missing,
    /// of another type, or of another value records nothing and returns false.
    ///
    /// The manifest is read without following a link. A failure to read it
    /// throws `ManifestUnreadable`: a link or other entry that is not a regular
    /// file, a file over `estateManifestMaxBytes`, or a read error. At most one
    /// byte past the limit is read, so a file that grows after the `lstat` is
    /// still never held whole.
    ///
    /// The in-memory connection is opened through `sqliteOpenV2`. A refusal there
    /// (`sqliteInitializeFailed`) propagates unchanged: it is not thrown as
    /// `ManifestUnreadable`, so `encryptedEstate(in:)` does not report it as an
    /// unreadable manifest.
    ///
    /// One leading UTF-8 byte-order mark is dropped. The JSON is then checked
    /// with SQLite's JSON functions on an in-memory connection, as the Rust
    /// port checks it. SQLite 3.39 and 3.53 were measured to read an escaped
    /// member name, a `\u0000` escape in a string, and nesting past 1000 levels
    /// differently; `manifestShapeCheck` refuses all three first, so the result
    /// does not depend on the SQLite release linked.
    static func manifestRecordsEncrypted(_ url: URL) throws -> Bool {
        func oversize(_ count: Int) -> ManifestUnreadable {
            ManifestUnreadable(detail: "\(estateManifestName) is \(count) bytes, more than the "
                + "\(estateManifestMaxBytes) an estate manifest may hold")
        }
        var info = stat()
        guard lstat(url.path, &info) == 0 else {
            throw ManifestUnreadable(
                detail: "inspect \(estateManifestName): \(osErrorText(code: errno))")
        }
        guard (info.st_mode & S_IFMT) == S_IFREG else {
            throw ManifestUnreadable(
                detail: "\(estateManifestName) is not a regular file (links are not followed)")
        }
        guard info.st_size <= Int64(estateManifestMaxBytes) else {
            throw oversize(Int(info.st_size))
        }
        let bytes: Data
        do {
            bytes = try readNoFollow(url, atMost: estateManifestMaxBytes + 1)
        } catch {
            throw ManifestUnreadable(detail: "read \(estateManifestName): \(osErrorText(error))")
        }
        // The file may have grown between the `lstat` and the read.
        guard bytes.count <= estateManifestMaxBytes else {
            throw ManifestUnreadable(detail: "\(estateManifestName) grew past the "
                + "\(estateManifestMaxBytes) bytes an estate manifest may hold while it was read")
        }
        let json = bytes.starts(with: utf8ByteOrderMark) ? Data(bytes.dropFirst(3)) : bytes
        // Validated, not decoded: the bytes are bound as read, so an embedded
        // NUL reaches SQLite exactly as the Rust port binds it.
        guard String(validating: json, as: UTF8.self) != nil else { return false }
        try manifestShapeCheck(json)
        let checkFailed = ManifestUnreadable(
            detail: "check \(estateManifestName): SQLite could not evaluate the manifest")
        var handle: OpaquePointer?
        guard try sqliteOpenV2(":memory:", &handle, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK,
            let db = handle
        else {
            sqlite3_close(handle)
            throw checkFailed
        }
        defer { sqlite3_close_v2(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, estateManifestEncryptedSQL, -1, &stmt, nil) == SQLITE_OK else {
            sqlite3_finalize(stmt)
            throw checkFailed
        }
        defer { sqlite3_finalize(stmt) }
        // SQLITE_TRANSIENT (-1): SQLite copies the bytes before the bind
        // returns, so the buffer need not outlive this call. The explicit byte
        // count binds every byte, NULs included; the trailing NUL only gives an
        // empty manifest a non-nil buffer and is not bound.
        let transient = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        let text = json.map { CChar(bitPattern: $0) } + [0]
        let bound = text.withUnsafeBufferPointer { buffer in
            sqlite3_bind_text(stmt, 1, buffer.baseAddress, Int32(json.count), transient)
        }
        guard bound == SQLITE_OK, sqlite3_step(stmt) == SQLITE_ROW else { throw checkFailed }
        return sqlite3_column_int64(stmt, 0) == 1
    }
}
