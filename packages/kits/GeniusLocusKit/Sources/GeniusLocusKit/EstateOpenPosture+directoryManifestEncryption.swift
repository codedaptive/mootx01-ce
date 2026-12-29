// EstateOpenPosture+directoryManifestEncryption.swift
//
// The declaration in the `estate.json` beside a database file.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import Foundation

extension EstateOpenPosture {

    /// The record of the estate whose directory holds the database, named by the
    /// directory's last component, or "" when it has none.
    ///
    /// The name is decoded lossily from the file-system bytes (invalid UTF-8 becomes
    /// U+FFFD), matching Rust's `directory_record`, so a directory name that is not
    /// UTF-8 still goes through the catalog's gate: its manifest is read and judged
    /// like any other, never skipped as if it declared nothing.
    static func directoryRecord(_ databaseURL: URL) -> EstateRecord {
        let directory = databaseURL.deletingLastPathComponent()
        let name = directory.withUnsafeFileSystemRepresentation { path -> String in
            guard let path else { return "" }
            let bytes = UnsafeRawBufferPointer(start: path, count: strlen(path))
            return String(decoding: bytes.split(separator: UInt8(ascii: "/")).last ?? bytes[..<0], as: UTF8.self)
        }
        return EstateRecord(name: name, directory: directory)
    }

    /// The encryption declared by the manifest in the database's own directory, read
    /// through the catalog's gate as the record named after that directory. Nil when
    /// there is no manifest; `Error.manifestRefused` when the catalog refuses it (a
    /// foreign name included) or the files beside it.
    static func directoryManifestEncryption(_ databaseURL: URL) throws -> EstateManifest.Encryption? {
        try manifestEncryption(directoryRecord(databaseURL))
    }
}
