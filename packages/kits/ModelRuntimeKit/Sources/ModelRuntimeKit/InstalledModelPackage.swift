import Foundation

/// The record `mootx01 models install` writes into every package it places,
/// as `model-package.json` at the package root: the package's id, kind and
/// runtime, the sha256 of the release tarball it came from, its weights ID,
/// and every file of the package with its sha256 and byte size, as the models
/// manifest pinned them.
///
/// Activation verifies a package directory that carries a record against it
/// before any descriptor is built (`verify(directory:)`): the directory must
/// hold exactly the listed files, each a regular file of its pinned size,
/// checked before any byte is read (an oversized file is never read), then of
/// its pinned sha256. A directory without a record (a hand-set development
/// path) is not checked here; the runtime manager still verifies each asset
/// against the descriptor before and after every load.
public struct InstalledModelPackage: Equatable, Sendable {
    /// The record's file name, at the package root.
    public static let fileName = "model-package.json"
    /// The only record layout this product reads.
    public static let schemaVersion: Int64 = 1
    /// A record lists file names and digests; anything larger is refused unread.
    public static let maximumBytes = 1 << 20

    public let id: String
    public let kind: String
    public let runtime: String
    /// The sha256 of the release tarball the package was extracted from; a
    /// re-install of the same tarball is a no-op.
    public let archiveSHA256: String
    public let weightsID: String
    public let files: [File]

    /// A record from its values, validated as `init(data:)` validates.
    ///
    /// - Throws: `InstalledModelPackageError` naming the broken rule.
    public init(id: String, kind: String, runtime: String, archiveSHA256: String, weightsID: String,
                files: [File]) throws {
        guard Self.isPackageID(id) else { throw InstalledModelPackageError("model package id is invalid") }
        guard !kind.isEmpty, !runtime.isEmpty else { throw InstalledModelPackageError("model package kind or runtime is empty") }
        guard Self.isDigest(archiveSHA256) else { throw InstalledModelPackageError("model package archive sha256 is invalid") }
        guard ModelWeightsID.isValid(weightsID) else { throw InstalledModelPackageError("model package weights_id is invalid") }
        guard !files.isEmpty else { throw InstalledModelPackageError("model package lists no files") }
        var seen = Set<String>()
        for file in files {
            guard Self.isPackagePath(file.path), file.path != Self.fileName else {
                throw InstalledModelPackageError("model package lists an invalid path")
            }
            guard Self.isDigest(file.sha256), file.bytes >= 0 else {
                throw InstalledModelPackageError("model package pins an invalid sha256 or size for \(file.path)")
            }
            guard seen.insert(file.path).inserted else { throw InstalledModelPackageError("model package lists \(file.path) twice") }
        }
        self.id = id; self.kind = kind; self.runtime = runtime
        self.archiveSHA256 = archiveSHA256; self.weightsID = weightsID
        self.files = files.sorted { $0.path < $1.path }
    }

    /// Parse and validate record bytes. Integers must be JSON integer
    /// literals; unknown keys are ignored.
    ///
    /// - Throws: `InstalledModelPackageError` naming the broken rule.
    public init(data: Data) throws {
        guard data.count <= Self.maximumBytes,
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw InstalledModelPackageError("model package record does not parse")
        }
        guard JSONIntegerLiteral.int64(root["schema_version"]) == Self.schemaVersion else {
            throw InstalledModelPackageError("model package record schema_version is unsupported")
        }
        func text(_ key: String) throws -> String {
            guard let value = root[key] as? String else { throw InstalledModelPackageError("model package record has no \(key)") }
            return value
        }
        guard let rawFiles = root["files"] as? [Any] else { throw InstalledModelPackageError("model package record has no files") }
        var files: [File] = []
        for raw in rawFiles {
            guard let entry = raw as? [String: Any], let path = entry["path"] as? String,
                  let sha = entry["sha256"] as? String, let bytes = JSONIntegerLiteral.int64(entry["bytes"]) else {
                throw InstalledModelPackageError("model package record has an invalid file entry")
            }
            files.append(File(path: path, sha256: sha, bytes: bytes))
        }
        try self.init(id: try text("id"), kind: try text("kind"), runtime: try text("runtime"),
                      archiveSHA256: try text("archive_sha256"), weightsID: try text("weights_id"), files: files)
    }
}
