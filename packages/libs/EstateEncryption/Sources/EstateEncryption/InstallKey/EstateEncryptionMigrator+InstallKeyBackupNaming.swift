import Foundation

extension EstateEncryptionMigrator {
    /// FNV-1a-64 over `bytes`, as 16 lowercase hex digits. The backup record
    /// name is this hash of the key directory's path. FNV is a naming hash,
    /// not a security primitive: a collision means two directories share a
    /// record name. The record carries its directory path, so a collision never
    /// yields another directory's key. A colliding record is unusable for this
    /// directory: a load with a good key fails with `installKeyUnavailable`, a
    /// load with no good key fails with `installKeyUnrecoverable` (SPEC § 8.5),
    /// and removal leaves the record in place (SPEC § 8.6a). Offset basis
    /// 0xcbf29ce484222325 and prime 0x100000001b3 are the published FNV-1a-64
    /// parameters.
    static func fnv1a64Hex<S: Sequence>(_ bytes: S) -> String where S.Element == UInt8 {
        var hash: UInt64 = 0xcbf2_9ce4_8422_2325
        for byte in bytes {
            hash ^= UInt64(byte)
            // Wrapping multiply: FNV is defined modulo 2^64.
            hash &*= 0x0000_0100_0000_01b3
        }
        let hex = String(hash, radix: 16)
        return String(repeating: "0", count: 16 - hex.count) + hex
    }

    /// The path string a backup record is keyed by: the key directory as
    /// given, made absolute (a relative path is joined to the current
    /// directory) and folded LEXICALLY over its components: empty and `.`
    /// components dropped, `..` drops the previous component (and stays at
    /// the root), no trailing slash. Nothing here consults the filesystem, so
    /// links are never resolved and the result does not depend on whether
    /// the directory exists. The rules are fixed so every port derives the same
    /// record name.
    ///
    /// Foundation's `standardizedFileURL` is deliberately not used: on Darwin
    /// it drops a leading `/private` only when the path exists, so the same
    /// directory would get one record name before it is created and another
    /// after.
    static func installKeyBackupDirectoryPath(_ directory: URL) -> String {
        var path = directory.path
        if !path.hasPrefix("/") {
            path = FileManager.default.currentDirectoryPath + "/" + path
        }
        var components: [Substring] = []
        for component in path.split(separator: "/", omittingEmptySubsequences: true) {
            switch component {
            case ".":
                continue
            case "..":
                // `popLast` on an empty list is a no-op: `..` at the root
                // stays at the root.
                _ = components.popLast()
            default:
                components.append(component)
            }
        }
        return "/" + components.joined(separator: "/")
    }

    /// Name of the backup record for the key directory `directory`.
    static func installKeyBackupRecordName(forDirectory directory: URL) -> String {
        fnv1a64Hex(installKeyBackupDirectoryPath(directory).utf8)
    }
}
