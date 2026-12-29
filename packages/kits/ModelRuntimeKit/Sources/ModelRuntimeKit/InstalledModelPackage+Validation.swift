import Foundation

extension InstalledModelPackage {
    /// A model package id: 1...128 characters of `a-z 0-9 . _ -`, starting
    /// with a letter or digit, so it is one path component and never `.`/`..`.
    public static func isPackageID(_ id: String) -> Bool {
        guard (1...128).contains(id.utf8.count), let first = id.utf8.first,
              (97...122).contains(first) || (48...57).contains(first) else { return false }
        return id.utf8.allSatisfy { (97...122).contains($0) || (48...57).contains($0) || $0 == 46 || $0 == 95 || $0 == 45 }
    }

    /// A package-relative path: `/`-separated, no empty, `.` or `..`
    /// component (so no leading `/`), no `\`, no NUL.
    public static func isPackagePath(_ path: String) -> Bool {
        !path.isEmpty && !path.contains("\\") && !path.contains("\0")
            && path.split(separator: "/", omittingEmptySubsequences: false).allSatisfy { !$0.isEmpty && $0 != "." && $0 != ".." }
    }

    static func isDigest(_ value: String) -> Bool {
        value.count == 64 && value.utf8.allSatisfy { (48...57).contains($0) || (97...102).contains($0) }
    }
}
