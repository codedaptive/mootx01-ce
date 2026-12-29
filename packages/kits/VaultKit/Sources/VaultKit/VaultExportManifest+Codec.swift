import Foundation

extension VaultExportManifest {
    /// Decode a manifest from any valid JSON layout (compact or pretty, `\/` or `/`),
    /// with arrays and objects nested at most `ManifestJSONValue.maximumDepth` deep.
    ///
    /// The root and `files` must be objects, `exportedAt` a string, `noteCount` and
    /// `version` (when present) integers, and each entry an object whose `sha256` is
    /// a string and whose `drawerID`, when present and not `null`, is a string. A
    /// manifest with no `noteCount` key gets the number of entries in `files` (a
    /// repeated file key counts once: the parser keeps its first value). Anything
    /// else throws `VaultKitError.adapterError`. Unknown keys at
    /// the top level and in entries are kept, and a number among them keeps its
    /// text exactly as read, whatever its size or precision.
    public static func decode(_ data: Data) throws -> VaultExportManifest {
        let root: ManifestJSONValue
        do {
            root = try ManifestJSONValue.parse(data)
        } catch {
            throw VaultKitError.adapterError("The export manifest is not valid JSON")
        }
        guard case .object(var top) = root else {
            throw VaultKitError.adapterError("The export manifest is not a JSON object")
        }
        let version = try top.removeValue(forKey: "version").map { try integer($0, "version") }
        guard case .string(let exportedAt)? = top.removeValue(forKey: "exportedAt") else {
            throw VaultKitError.adapterError("The export manifest's exportedAt is missing or not a string")
        }
        let noteCount = top.removeValue(forKey: "noteCount")
        guard case .object(let rawFiles)? = top.removeValue(forKey: "files") else {
            throw VaultKitError.adapterError("The export manifest's files is missing or not an object")
        }
        return VaultExportManifest(
            version: version, exportedAt: exportedAt,
            noteCount: try noteCount.map { try integer($0, "noteCount") } ?? rawFiles.count,
            files: try rawFiles.mapValues(entry), unknown: top
        )
    }

    /// The manifest as canonical JSON bytes: compact, keys sorted by UTF-8 bytes,
    /// minimal string escaping, `drawerID` omitted when `nil`, `version` omitted
    /// when `nil`, unknown numbers in their text as read, no trailing newline.
    /// `ManifestJSONValue.canonicalJSON` gives the exact form.
    public func encoded() -> Data {
        var top = unknown
        top["version"] = version.map { .number(String($0)) }
        top["exportedAt"] = .string(exportedAt)
        top["noteCount"] = .number(String(noteCount))
        top["files"] = .object(files.mapValues { stamp in
            var members = stamp.unknown
            members["sha256"] = .string(stamp.sha256)
            members["drawerID"] = stamp.drawerID.map(ManifestJSONValue.string)
            return .object(members)
        })
        return Data(ManifestJSONValue.object(top).canonicalJSON.utf8)
    }

    /// The manifest a merge starts from: `existing` decoded, or an empty version-2
    /// manifest when there is none. A manifest newer than `schemaVersion` throws
    /// `VaultKitError.adapterError`, so a merge never rewrites a format it does not know.
    static func mergeBase(_ existing: Data?) throws -> VaultExportManifest {
        guard let existing else {
            return VaultExportManifest(version: schemaVersion, exportedAt: "", noteCount: 0, files: [:])
        }
        let manifest = try decode(existing)
        if let version = manifest.version, version > schemaVersion {
            throw VaultKitError.adapterError(
                "The export manifest has version \(version), newer than \(schemaVersion), so it is left unchanged")
        }
        return manifest
    }

    /// A known integer key: a number whose `Double` value is an exact `Int`, so
    /// `2.0` and `1e0` are accepted.
    private static func integer(_ value: ManifestJSONValue, _ key: String) throws -> Int {
        guard case .number(let text) = value, let number = Double(text), let result = Int(exactly: number) else {
            throw VaultKitError.adapterError("The export manifest's \(key) is not an integer")
        }
        return result
    }

    private static func entry(_ value: ManifestJSONValue) throws -> VaultExportManifestEntry {
        guard case .object(var members) = value,
              case .string(let sha256)? = members.removeValue(forKey: "sha256") else {
            throw VaultKitError.adapterError("An export manifest entry has no string sha256")
        }
        switch members.removeValue(forKey: "drawerID") {
        case nil, .null?:
            return VaultExportManifestEntry(sha256: sha256, drawerID: nil, unknown: members)
        case .string(let drawerID)?:
            return VaultExportManifestEntry(sha256: sha256, drawerID: drawerID, unknown: members)
        default:
            throw VaultKitError.adapterError("An export manifest entry's drawerID is not a string")
        }
    }
}
