// HarnessMemoryRestore+Write.swift
//
// Harness Memory Mode: restore's file writes. Overview: HarnessMemoryPaths.swift.

import Foundation

extension HarnessMemoryRestore {

    /// Write one row to `<projectsURL>/<slug>/memory/<fileName>` with its id in
    /// front matter. Makes no estate call.
    /// (observability: harness.restore.count)
    static func restoreRecord(
        _ record: HarnessMemoryRecord,
        slug: String,
        fileName: String,
        projectsURL: URL
    ) -> RestoreResult {
        let memoryDirURL = HarnessMemoryPaths.memoryDirURL(projectsURL: projectsURL, slug: slug)
        let targetURL = memoryDirURL.appendingPathComponent(fileName)

        // Refuse to overwrite.
        if FileManager.default.fileExists(atPath: targetURL.path) {
            return RestoreResult(
                location: record.location, filePath: targetURL.path,
                outcome: .skipped("File already exists — not overwriting")
            )
        }

        let onDisk = HarnessMemoryFrontMatter.inject(record.content, memoryId: record.id)
        do {
            try FileManager.default.createDirectory(
                at: memoryDirURL, withIntermediateDirectories: true
            )
            try onDisk.write(to: targetURL, atomically: true, encoding: .utf8)
        } catch {
            return RestoreResult(
                location: record.location, filePath: targetURL.path,
                outcome: .failed("Write failed: \(error)")
            )
        }

        return RestoreResult(
            location: record.location, filePath: targetURL.path, outcome: .restored
        )
    }

    /// Write a `MEMORY.md` index listing the files restored for one slug.
    /// `results` must already be limited to that slug.
    ///
    /// Bytes are pinned in both ports: a front matter block holding only
    /// `moot_generated_index: true`, then `# Memory Index`, a blank line, and
    /// one `- [<name>](<name>)` line per restored file other than `MEMORY.md`,
    /// sorted by file name in byte order. The marker lets a later re-enable
    /// discard the file instead of filing it; the estate holds the inventory.
    /// Nothing is written when no file was restored for the slug.
    static func regenerateMemoryMD(
        at url: URL,
        results: [RestoreResult],
        slug: String
    ) {
        let restoredNames = results.compactMap { r -> String? in
            guard case .restored = r.outcome else { return nil }
            let name = URL(fileURLWithPath: r.filePath).lastPathComponent
            guard name != "MEMORY.md" else { return nil }
            return name
        }
        guard !restoredNames.isEmpty else { return }
        // Byte order, not locale order.
        let sortedNames = restoredNames.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
        let body = "# Memory Index\n\n" + sortedNames.map { "- [\($0)](\($0))\n" }.joined()
        let index = HarnessMemoryFrontMatter.inject(
            body, key: HarnessMemoryFrontMatter.generatedIndexKey, value: "true"
        )
        try? index.write(to: url, atomically: true, encoding: .utf8)
    }
}
