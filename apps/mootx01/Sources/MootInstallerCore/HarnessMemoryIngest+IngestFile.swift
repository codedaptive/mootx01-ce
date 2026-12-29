// HarnessMemoryIngest+IngestFile.swift
//
// Harness Memory Mode: ingest of one file. Overview: HarnessMemoryPaths.swift.

import Foundation

extension HarnessMemoryIngest {

    /// Ingest a single file from a project's memory directory into the estate.
    ///
    /// MOVE semantics: estate write → confirm →
    /// delete source. Source is NEVER deleted before a confirmed write.
    ///
    /// A file written by `HarnessMemoryRestore` carries its estate id in
    /// `moot_memory_id` front matter. The front matter is stripped first; the
    /// estate only ever sees the body. When that id resolves to a live row at
    /// the ingested file's own location (`harness-import/<slug>/<name>` or
    /// `harness/<slug>/<name>`):
    ///   - body equals the row content → `.matched`: file removed, row untouched.
    ///   - body differs → `.filed`: the old row is left untouched (harness
    ///     memory never supersedes and never revives) and the new body is
    ///     filed fresh at the row's location via a single `moot_file_memory`
    ///     call, so the estate gains a second row for that (slug, filename)
    ///     pair.
    /// No id, an unknown id, or a row at another location also files the body
    /// fresh, at `harness-import/<slug>/<name>`.
    ///
    /// A `MEMORY.md` (case-insensitive) with no memory id and the
    /// `moot_generated_index: true` marker is the index restore generated for
    /// the slug: it is removed and reported `.discardedIndex` with no estate
    /// call, so a disable → enable cycle adds no row. A `MEMORY.md` with
    /// neither marker (authored, first enable) is filed with kind `list`.
    /// (observability: harness.ingest.matched.count, harness.ingest.filed.count)
    ///
    /// - Parameters:
    ///   - fileURL: URL of the source file.
    ///   - projectSlug: the project directory name (used in the location hint).
    ///   - daemon: estate client; injected for testability.
    ///   - now: current time, passed as a parameter for determinism in tests.
    public static func ingestFile(
        _ fileURL: URL,
        projectSlug: String,
        daemon: some DaemonClient,
        now: Date = Date()
    ) async -> IngestResult {
        let fileName = fileURL.lastPathComponent
        func result(_ outcome: IngestResult.Outcome) -> IngestResult {
            IngestResult(
                filePath: fileURL.path, projectSlug: projectSlug, fileName: fileName,
                outcome: outcome
            )
        }

        // Location hint format: harness-import/<slug>/<filename>
        // The exact hint IS the reconstruction key for restore on disable —
        // filename and slug are preserved verbatim so restore lands at the
        // original path. Rows born in the estate via the capture hook live at
        // harness/<slug>/<filename> and restore to the same disk path.
        let importLocation = "harness-import/\(projectSlug)/\(fileName)"
        let capturedLocation = "harness/\(projectSlug)/\(fileName)"
        // MEMORY.md index files use kind=list so the estate grades them
        // differently from prose memories.
        let kind: String? = fileName.lowercased() == "memory.md" ? "list" : nil

        // Read the file's modification time for temporally correct event_time.
        let mtime: Date
        do {
            let attrs = try FileManager.default.attributesOfItem(atPath: fileURL.path)
            mtime = attrs[.modificationDate] as? Date ?? now
        } catch {
            return result(.failed("Could not read mtime: \(error)"))
        }

        let rawContent: String
        do {
            rawContent = try String(contentsOf: fileURL, encoding: .utf8)
        } catch {
            return result(.failed("Could not read file: \(error)"))
        }
        let (memoryId, body) = HarnessMemoryFrontMatter.strip(rawContent)

        // Restore-generated index: a client artifact, never an estate row.
        if memoryId == nil, kind == "list",
           HarnessMemoryFrontMatter.strip(body, key: HarnessMemoryFrontMatter.generatedIndexKey).value == "true" {
            removeSource(fileURL)
            return result(.discardedIndex)
        }

        // Restored file: match it to its row by id.
        if let memoryId {
            let existing: HarnessMemoryRecord?
            do {
                existing = try await daemon.getMemory(id: memoryId)
            } catch {
                // A transport failure leaves the question open; filing fresh here
                // could duplicate a row the estate still holds.
                return result(.failed("Estate lookup failed for \(memoryId): \(error)"))
            }
            if let row = existing,
               row.location == importLocation || row.location == capturedLocation {
                if row.content == body {
                    removeSource(fileURL)
                    return result(.matched)
                }
                // Content changed on disk: file the new body as a fresh memory
                // at the same location. Harness memory never supersedes and
                // never revives — the old row is left untouched, and the new
                // content lands as its own row via a single moot_file_memory call.
                if let reason = await fileBody(
                    body, location: row.location, fileName: fileName,
                    mtime: mtime, kind: kind, daemon: daemon
                ) {
                    return result(.failed(reason))
                }
                removeSource(fileURL)
                return result(.filed)
            }
        }

        // File to estate — confirm — delete source.
        // (observability: harness.ingest.filed.count, harness.ingest.removed.count)
        if let reason = await fileBody(
            body, location: importLocation, fileName: fileName,
            mtime: mtime, kind: kind, daemon: daemon
        ) {
            return result(.failed(reason))
        }
        removeSource(fileURL)
        return result(.filed)
    }
}
