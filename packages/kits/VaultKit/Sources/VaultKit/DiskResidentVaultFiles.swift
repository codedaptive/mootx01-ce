import Foundation
import MootProductIdentity

/// The resident vault files on disk: reads and writes go through `ObsidianAdapter`
/// and the file system under `vaultURL`.
struct DiskResidentVaultFiles: ResidentVaultFiles {

    let vaultURL: URL

    init(vaultURL: URL) {
        self.vaultURL = vaultURL
    }

    func isDirectory() -> Bool {
        var isDir: ObjCBool = false
        return FileManager.default.fileExists(atPath: vaultURL.path, isDirectory: &isDir) && isDir.boolValue
    }

    /// Walk the vault directory and collect all .md file modification dates,
    /// keyed by vault-relative path. Resolve root and file aliases alike so a
    /// symlinked root retains nested paths. Hidden files and non-.md files are ignored.
    func markdownModificationDates() -> [String: Date] {
        var snapshot: [String: Date] = [:]
        let root = vaultURL.resolvingSymlinksInPath().standardizedFileURL
        let rootPath = root.path
        guard let enumerator = FileManager.default.enumerator(
            at: root,
            includingPropertiesForKeys: [.contentModificationDateKey, .isSymbolicLinkKey],
            options: [.skipsHiddenFiles]
        ) else { return snapshot }

        for case let url as URL in enumerator {
            guard url.pathExtension == "md" else { continue }
            // Skip symlinks — ObsidianAdapter already rejects them on import;
            // this prevents spurious poll events and avoids external-path traversal.
            let isSymlink = (try? url.resourceValues(forKeys: [.isSymbolicLinkKey]))?
                .isSymbolicLink ?? false
            guard !isSymlink else { continue }
            let filePath = url.resolvingSymlinksInPath().standardizedFileURL.path
            // Per scalar: a leading U+0301 below the root merges with the `/` into one Character.
            guard MootProductIdentity.hasUnicodeScalarPrefix(filePath, rootPath + "/") else { continue }
            let rel = String(filePath.unicodeScalars.dropFirst(rootPath.unicodeScalars.count + 1))
            let mod = (try? url.resourceValues(forKeys: [.contentModificationDateKey]))?
                .contentModificationDate
            snapshot[rel] = mod ?? Date.distantPast
        }
        return snapshot
    }

    func notes(includingPaths: Set<String>?) throws -> [NoteIR] {
        try ObsidianAdapter().toIR(vaultURL: vaultURL, includingPaths: includingPaths)
    }

    func text(at relativePath: String) throws -> String {
        try readContainedVaultFile(relativePath, under: vaultURL)
    }

    func write(_ notes: [NoteIR], progress: VaultProgress?, withholding: Set<String>) throws {
        try ObsidianAdapter().fromIR(notes, to: vaultURL, progress: progress, withholding: withholding)
    }

    func readManifest() throws -> VaultExportManifest? {
        try VaultExportManifest.read(vaultURL: vaultURL)
    }

    func mergeManifest(_ stamps: [String: VaultExportManifestEntry], stampedAt: Date) throws {
        try VaultExportManifest.merge(stamps, stampedAt: stampedAt, vaultURL: vaultURL)
    }
}
