// FileManagerLaneVerifierStore.swift
//
// The manager lane verifier kept as an owner-only JSON file. The file holds the verifier
// only, never the password; nothing here logs a key.

import Foundation
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// The verifier as JSON in `<directory>/manager-lane-verifier.json`, written atomically
/// with POSIX mode 0600. The file holds the verifier only, never the password.
public struct FileManagerLaneVerifierStore: ManagerLaneVerifierStore {
    public static let fileName = "manager-lane-verifier.json"
    /// The largest file `load()` accepts: 4096 bytes. A verifier encodes to well under
    /// that, so a larger file is damage, and it is never read whole.
    public static let maximumFileBytes = 4096

    private let fileURL: URL

    public init(directory: URL) {
        fileURL = directory.appendingPathComponent(Self.fileName)
    }

    /// The stored verifier, or nil when the file is absent. Reads at most
    /// `maximumFileBytes + 1` bytes and hands them to `decodeVerifier`; throws when the
    /// file cannot be read or `decodeVerifier` throws. A setup writes a new file without
    /// reading this one.
    public func load() async throws -> ManagerLaneVerifier? {
        guard FileManager.default.fileExists(atPath: fileURL.path) else { return nil }
        let handle = try FileHandle(forReadingFrom: fileURL)
        defer { try? handle.close() }
        return try Self.decodeVerifier(handle.read(upToCount: Self.maximumFileBytes + 1) ?? Data())
    }

    /// The verifier the file's bytes encode. Throws when `bytes` is longer than
    /// `maximumFileBytes`, or does not decode as a verifier (an earlier format or damage).
    public static func decodeVerifier(_ bytes: Data) throws -> ManagerLaneVerifier {
        guard bytes.count <= maximumFileBytes else { throw ManagerLaneFileError(call: "read", code: EFBIG) }
        return try JSONDecoder().decode(ManagerLaneVerifier.self, from: bytes)
    }

    public func save(_ verifier: ManagerLaneVerifier) async throws {
        try ManagerLaneFileWriter.writeAtomically(JSONEncoder().encode(verifier), to: fileURL)
    }
}
