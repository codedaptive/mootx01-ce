import Foundation

extension Installer {
    public static func backupExisting(at configURL: URL) throws {
        _ = try BackupBeside.copy(configURL, marker: "bak")
    }
}
