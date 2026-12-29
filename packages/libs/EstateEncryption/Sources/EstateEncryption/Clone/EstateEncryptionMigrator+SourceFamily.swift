import Foundation

extension EstateEncryptionMigrator {
    /// The path `path` names once every symbolic link and `.`/`..` segment is
    /// resolved, by `realpath(3)`. Rust's `canonicalize` is the same resolution,
    /// so the two ports agree on a dangling link. A path that does not resolve
    /// itself resolves through its parent: the parent is resolved and the last
    /// component appended. Nil when the parent does not resolve either, or the
    /// last component is `.` or `..`.
    private static func resolvedPath(_ path: String) -> String? {
        if let resolved = realpath(path, nil) {
            defer { free(resolved) }
            return String(cString: resolved)
        }
        // Split the string rather than go through URL: a relative path's parent
        // must be resolved against the working directory, not a URL base.
        let parentPath: String
        let name: String
        if let slash = path.lastIndex(of: "/") {
            name = String(path[path.index(after: slash)...])
            parentPath = slash == path.startIndex ? "/" : String(path[..<slash])
        } else {
            name = path
            parentPath = "."
        }
        guard !name.isEmpty, name != ".", name != ".." else { return nil }
        guard let parentResolved = realpath(parentPath, nil) else { return nil }
        defer { free(parentResolved) }
        let parent = String(cString: parentResolved)
        return parent == "/" ? "/" + name : parent + "/" + name
    }

    /// True when `destination`, once resolved, is `source` or one of the source's
    /// `-wal`, `-shm` or `-journal` names. The source is resolved first and each
    /// sibling name is built from that, so the comparison holds whether or not the
    /// sibling exists. A destination that does not resolve is not the source.
    /// Internal, not private: its one caller is in EstateEncryptionMigrator+ExportEncryptedCopy.swift.
    static func namesSourceFamily(source: String, destination: String) -> Bool {
        guard let sourceFull = resolvedPath(source),
              let destinationFull = resolvedPath(destination)
        else { return false }
        return ["", "-wal", "-shm", "-journal"].contains { destinationFull == sourceFull + $0 }
    }

    /// What is at a path, read with `lstat` so a symbolic link counts even when its
    /// target is absent. `absent` is `lstat` failing with ENOENT and nothing else.
    /// Any other failure is `unknown`: the caller refuses it as "could not be
    /// checked" rather than treating the path as free.
    /// Internal, not private: `entryState` returns it, and its one user is in EstateEncryptionMigrator+ExportEncryptedCopy.swift.
    enum EntryState {
        case absent
        case present
        case unknown
    }

    /// Internal, not private: its one caller is in EstateEncryptionMigrator+ExportEncryptedCopy.swift.
    static func entryState(atPath path: String) -> EntryState {
        var info = stat()
        if lstat(path, &info) == 0 { return .present }
        return errno == ENOENT ? .absent : .unknown
    }

    /// True when the open file `descriptor` has the device and inode of `source`
    /// or of its `-wal`, `-shm` or `-journal`, each followed through links and
    /// tried under both the spelled and the resolved source path. A sibling that
    /// does not exist cannot match and is skipped. Nil when the descriptor
    /// cannot be examined: the caller refuses that as "could not be checked".
    /// Internal, not private: its one caller is in EstateEncryptionMigrator+ExportEncryptedCopy.swift.
    static func createdFileIsSourceFamily(source: String, descriptor: Int32) -> Bool? {
        var created = stat()
        guard fstat(descriptor, &created) == 0 else { return nil }
        var bases = [source]
        if let resolved = resolvedPath(source), resolved != source { bases.append(resolved) }
        for base in bases {
            for suffix in ["", "-wal", "-shm", "-journal"] {
                var info = stat()
                if stat(base + suffix, &info) == 0,
                   info.st_dev == created.st_dev, info.st_ino == created.st_ino {
                    return true
                }
            }
        }
        return false
    }
}
