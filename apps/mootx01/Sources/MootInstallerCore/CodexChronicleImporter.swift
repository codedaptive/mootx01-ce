// CodexChronicleImporter.swift
//
// Codex-native memory: import of Codex Chronicle Markdown into the estate.

import CryptoKit
import Foundation

public enum CodexChronicleImporter {
    public static func markdownFiles(root: URL) -> [URL] {
        guard let enumerator = FileManager.default.enumerator(
            at: root,
            includingPropertiesForKeys: [.isRegularFileKey, .isSymbolicLinkKey],
            options: [.skipsHiddenFiles, .skipsPackageDescendants]) else { return [] }
        return enumerator.compactMap { item -> URL? in
            guard let url = item as? URL, url.pathExtension.lowercased() == "md",
                  let values = try? url.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey]),
                  values.isRegularFile == true, values.isSymbolicLink != true else { return nil }
            return url
        }.sorted { $0.path < $1.path }
    }

    public static func sha256(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    public static func run(
        root: URL,
        homeDirectory: URL,
        daemon: some DaemonClient,
        now: Date = Date()
    ) async -> ChronicleImportSummary {
        let indexURL = CodexMemoryPaths.chronicleIndex(homeDirectory: homeDirectory)
        var index = (try? Data(contentsOf: indexURL))
            .flatMap { try? JSONDecoder().decode(ChronicleImportIndex.self, from: $0) }
            ?? ChronicleImportIndex()
        var summary = ChronicleImportSummary()
        for file in markdownFiles(root: root) {
            guard let data = try? Data(contentsOf: file), let body = String(data: data, encoding: .utf8) else {
                summary.failed += 1
                continue
            }
            let digest = sha256(data)
            if index.hashes.values.contains(digest) {
                summary.duplicates += 1
                continue
            }
            let rootPath = root.resolvingSymlinksInPath().standardizedFileURL.path
            let filePath = file.resolvingSymlinksInPath().standardizedFileURL.path
            let prefix = rootPath.hasSuffix("/") ? rootPath : rootPath + "/"
            guard filePath.hasPrefix(prefix) else {
                summary.failed += 1
                continue
            }
            let relative = String(filePath.dropFirst(prefix.count))
            let provenance = """
            MOOTx01 import provenance:
            - source: Codex Chronicle generated Markdown
            - source_path: \(relative)
            - source_sha256: \(digest)
            - confirmation: unconfirmed

            \(body)
            """
            do {
                let subject = HarnessMemoryIngest.extractSubject(from: provenance, fileName: relative)
                let ok = try await daemon.fileMemory(
                    location: "codex-chronicle/\(relative)", content: provenance,
                    subject: subject,
                    eventTime: (try? file.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate) ?? now,
                    kind: "document")
                if ok {
                    index.hashes[relative] = digest
                    summary.imported += 1
                } else { summary.failed += 1 }
            } catch { summary.failed += 1 }
        }
        if let data = try? JSONEncoder().encode(index) {
            try? FileManager.default.createDirectory(
                at: indexURL.deletingLastPathComponent(), withIntermediateDirectories: true)
            try? data.write(to: indexURL, options: .atomic)
            try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: indexURL.path)
        }
        return summary
    }
}
