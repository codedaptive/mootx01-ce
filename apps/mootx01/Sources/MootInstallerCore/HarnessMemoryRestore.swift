import Foundation

public enum HarnessMemoryRestore {

    static let locationPrefixes: Set<String> = ["harness-import", "harness"]

    public static func listingFailure(in results: [RestoreResult]) -> String? {
        results.count == 1 ? results[0].listingError : nil
    }

    public static func restore(
        homeDirectory: URL,
        daemon: some DaemonClient,
        accept: (_ slug: String, _ fileCount: Int) -> Bool
    ) async -> [RestoreResult] {
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: homeDirectory)
        var results: [RestoreResult] = []

        let records: [HarnessMemoryRecord]
        do {
            records = try await daemon.listMemories(locationPrefix: "harness")
        } catch {
            return [RestoreResult(
                location: "harness", filePath: "",
                outcome: .failed("Estate enumeration failed: \(error)"), listingError: "\(error)"
            )]
        }

        var seenIds = Set<String>()
        var bySlug: [String: [(record: HarnessMemoryRecord, fileName: String)]] = [:]
        for record in records where !record.isSuperseded {
            guard seenIds.insert(record.id).inserted else { continue }
            guard let target = restoreTarget(location: record.location) else {
                let head = record.location.split(separator: "/", maxSplits: 1).first.map(String.init) ?? ""
                if locationPrefixes.contains(head) {
                    results.append(RestoreResult(
                        location: record.location, filePath: "",
                        outcome: .skipped("Cannot derive file path from location '\(record.location)'")
                    ))
                }
                continue
            }
            bySlug[target.slug, default: []].append((record, target.fileName))
        }

        for slug in bySlug.keys.sorted(by: { $0.utf8.lexicographicallyPrecedes($1.utf8) }) {
            let entries = bySlug[slug] ?? []
            guard accept(slug, entries.count) else { continue }
            let slugResults = entries.map {
                restoreRecord($0.record, slug: slug, fileName: $0.fileName, projectsURL: projectsURL)
            }
            results.append(contentsOf: slugResults)

            let memoryDirURL = HarnessMemoryPaths.memoryDirURL(projectsURL: projectsURL, slug: slug)
            let memoryMDURL = memoryDirURL.appendingPathComponent("MEMORY.md")
            if FileManager.default.fileExists(atPath: memoryDirURL.path),
               !FileManager.default.fileExists(atPath: memoryMDURL.path) {
                regenerateMemoryMD(at: memoryMDURL, results: slugResults, slug: slug)
            }
        }

        return results
    }

    static func restoreTarget(location: String) -> (slug: String, fileName: String)? {
        let parts = location.split(separator: "/", omittingEmptySubsequences: false).map(String.init)
        guard parts.count == 3, locationPrefixes.contains(parts[0]),
              isOneSegment(parts[1]), isOneSegment(parts[2]) else { return nil }
        return (parts[1], parts[2])
    }

    private static func isOneSegment(_ name: String) -> Bool {
        !name.isEmpty && !name.contains("\\") && !name.contains(":")
            && !HarnessMemoryPaths.isHiddenOrTraversal(name)
    }
}
