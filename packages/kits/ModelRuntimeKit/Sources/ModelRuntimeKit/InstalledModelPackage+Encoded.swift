import Foundation

extension InstalledModelPackage {
    /// The record's bytes: sorted keys, files sorted by path.
    public func encoded() throws -> Data {
        let root: [String: Any] = [
            "schema_version": Self.schemaVersion, "id": id, "kind": kind, "runtime": runtime,
            "archive_sha256": archiveSHA256, "weights_id": weightsID,
            "files": files.map { ["path": $0.path, "sha256": $0.sha256, "bytes": $0.bytes] as [String: Any] },
        ]
        return try JSONSerialization.data(withJSONObject: root, options: [.prettyPrinted, .sortedKeys])
    }
}
