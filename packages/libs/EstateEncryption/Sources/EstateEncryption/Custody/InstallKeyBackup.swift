import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Where the backup of an install key is kept. One record per key
    /// directory; see `installKeyBackupRecordName(forDirectory:)`.
    ///
    /// Swift carries only the directory form; there is no Windows Swift build.
    public enum InstallKeyBackup: Equatable, Sendable {
        /// A folder only the user can reach (0700), one 0600 record file per
        /// key directory. Created on first write if absent.
        case directory(URL)

        /// The backup folder. Swift has only the directory form, so this is
        /// total; it keeps the custody code free of unreachable branches.
        var folder: URL {
            switch self {
            case .directory(let url): return url
            }
        }

        public static func platformDefault() throws -> InstallKeyBackup {
            try platformDefault(
                home: ProcessInfo.processInfo.environment["HOME"], product: .mootx01)
        }

        public static func platformDefault(home: String?) throws -> InstallKeyBackup {
            try platformDefault(home: home, folderName: installKeyBackupFolderName)
        }

        public static func platformDefault(
            home: String?, product: InstallKeyBackupProduct
        ) throws -> InstallKeyBackup {
            guard isPlainBackupName(product.registrySegment) else {
                let shown = escapeControlScalars(product.registrySegment)
                throw MigrationError.installKeyUnavailable(
                    path: "Software\\\(shown)\\InstallKeyBackup",
                    detail: "the install key backup registry segment \"\(shown)\" is not a single key "
                        + "name; use a name that is not empty, \".\" or \"..\" and has no \"/\", "
                        + "\"\\\", control or bidi characters")
            }
            return try platformDefault(home: home, folderName: product.folderName)
        }

        public static func platformDefault(home: String?, folderName: String) throws -> InstallKeyBackup {
            guard isPlainBackupName(folderName) else {
                let shown = escapeControlScalars(folderName)
                throw MigrationError.installKeyUnavailable(
                    path: "$HOME/\(shown)",
                    detail: "the install key backup folder name \"\(shown)\" is not a single folder "
                        + "name; use a name that is not empty, \".\" or \"..\" and has no \"/\", "
                        + "\"\\\", control or bidi characters")
            }
            guard let home, !home.isEmpty else {
                throw MigrationError.installKeyUnavailable(
                    path: "$HOME/\(folderName)",
                    detail: "HOME is not set, so there is no place to keep the install key "
                        + "backup; set HOME to your home directory and start again")
            }
            guard home.hasPrefix("/") else {
                let shown = escapeControlScalars(home)
                throw MigrationError.installKeyUnavailable(
                    path: "$HOME/\(folderName)",
                    detail: "HOME is \"\(shown)\", which is not an absolute path, so the install key "
                        + "backup folder would depend on the current directory; set HOME to your "
                        + "home directory and start again")
            }
            return .directory(
                URL(fileURLWithPath: home, isDirectory: true)
                    .appendingPathComponent(folderName, isDirectory: true))
        }

        private static func isPlainBackupName(_ name: String) -> Bool {
            !["", ".", ".."].contains(name)
                && !name.unicodeScalars.contains(where: {
                    $0 == "/" || $0 == "\\" || isEscapedInDisplay($0)
                })
        }

        private static func escapeControlScalars(_ value: String) -> String {
            var out = ""
            for scalar in value.unicodeScalars {
                if isEscapedInDisplay(scalar) {
                    out += "\\u{" + String(scalar.value, radix: 16) + "}"
                } else {
                    out.unicodeScalars.append(scalar)
                }
            }
            return out
        }
    }
}
#endif
