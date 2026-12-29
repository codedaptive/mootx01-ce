// HarnessMemoryIngest.swift
//
// Harness Memory Mode: the ingest walker. Overview: HarnessMemoryPaths.swift.

import Foundation
import MootProductIdentity
import os

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootInstallerCore.HarnessMemory")

/// Scans `~/.claude/projects/*/memory/` and ingests files into the estate
/// with MOVE semantics: file → confirmed estate write → delete source.
/// Failure at any step leaves the source untouched.
public enum HarnessMemoryIngest {

    public static func scanProjects(homeDirectory: URL) -> [String: [URL]] {
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: homeDirectory)
        guard let projectDirs = try? FileManager.default.contentsOfDirectory(
            at: projectsURL,
            includingPropertiesForKeys: [.isDirectoryKey],
            options: [.skipsHiddenFiles]
        ) else { return [:] }

        var result: [String: [URL]] = [:]
        for projectDir in projectDirs {
            guard (try? projectDir.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
            else { continue }
            let slug = projectDir.lastPathComponent
            let memoryDir = HarnessMemoryPaths.memoryDirURL(projectsURL: projectsURL, slug: slug)
            guard let files = try? FileManager.default.contentsOfDirectory(
                at: memoryDir,
                includingPropertiesForKeys: [.contentModificationDateKey],
                options: [.skipsHiddenFiles]
            ) else { continue }
            let valid = files.filter { !HarnessMemoryPaths.isHiddenOrTraversal($0.lastPathComponent) }
            if !valid.isEmpty { result[slug] = valid }
        }
        return result
    }

    /// File `body` at `location`. Returns nil on a confirmed write, otherwise
    /// the failure reason for the caller's `.failed` outcome.
    static func fileBody(
        _ body: String,
        location: String,
        fileName: String,
        mtime: Date,
        kind: String?,
        daemon: some DaemonClient
    ) async -> String? {
        let subject = extractSubject(from: body, fileName: fileName)
        do {
            let confirmed = try await daemon.fileMemory(
                location: location, content: body, subject: subject, eventTime: mtime, kind: kind
            )
            return confirmed ? nil : "Estate write not confirmed"
        } catch {
            return "Estate write failed: \(error)"
        }
    }

    /// Remove the source file after the estate confirmed it holds the content.
    /// A removal failure is logged, not reported: the estate write stands and
    /// the stray file is swept on the next enable.
    static func removeSource(_ fileURL: URL) {
        do {
            try FileManager.default.removeItem(at: fileURL)
        } catch {
            log.warning(
                "Source removal failed after the estate confirmed the content (\(fileURL.path, privacy: .public)): \(error)"
            )
        }
    }

    /// One summary line over a set of ingest results, in a fixed word order:
    /// `filed N, matched N, discarded indexes N,
    /// removed N, skipped N`. `filed` counts `.filed` (rows the estate gained),
    /// `matched` counts `.matched` (nothing written), `removed` counts every
    /// source file that left the disk (filed, matched, discarded), and
    /// `skipped` counts `.skipped` and `.failed` (the file is still on disk).
    /// A matched file never contributes to `filed`.
    public static func summaryLine(_ results: [IngestResult]) -> String {
        var filed = 0, matched = 0, discarded = 0, skipped = 0
        for result in results {
            switch result.outcome {
            case .filed: filed += 1
            case .matched: matched += 1
            case .discardedIndex: discarded += 1
            case .skipped, .failed: skipped += 1
            }
        }
        let removed = filed + matched + discarded
        return "filed \(filed), matched \(matched), discarded indexes \(discarded), removed \(removed), skipped \(skipped)"
    }

    /// Generate a subject line for estate filing from file content.
    ///
    /// Returns the first non-blank, non-heading (`#`) line of `content`, trimmed
    /// and truncated to 120 characters. Falls back to the filename stem (dropping
    /// `.md` extension) when the content contains only blank lines or headings.
    /// The 120-char cap matches the estate's subject length contract.
    public static func extractSubject(from content: String, fileName: String) -> String {
        let lines = content.components(separatedBy: .newlines)
        if let line = lines.first(where: {
            let trimmed = $0.trimmingCharacters(in: .whitespaces)
            return !trimmed.isEmpty && !trimmed.hasPrefix("#")
        }) {
            let trimmed = line.trimmingCharacters(in: .whitespacesAndNewlines)
            return String(trimmed.prefix(120))
        }
        // Fallback: filename stem when content is all headings or blank lines.
        let stem = fileName.hasSuffix(".md") ? String(fileName.dropLast(3)) : fileName
        return String(stem.prefix(120))
    }

    public static func removeEmptyMemoryDir(projectSlug: String, homeDirectory: URL) {
        let memoryDirURL = HarnessMemoryPaths.memoryDirURL(
            projectsURL: HarnessMemoryPaths.claudeProjectsURL(homeDirectory: homeDirectory), slug: projectSlug
        )
        let contents = (try? FileManager.default.contentsOfDirectory(
            atPath: memoryDirURL.path)) ?? []
        if contents.isEmpty {
            try? FileManager.default.removeItem(at: memoryDirURL)
        }
    }
}
