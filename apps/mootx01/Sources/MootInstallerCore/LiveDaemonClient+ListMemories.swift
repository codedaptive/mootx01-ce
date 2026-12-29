// LiveDaemonClient+ListMemories.swift
//
// Harness Memory Mode: paged memory listing. Overview: HarnessMemoryPaths.swift.

import Foundation

extension LiveDaemonClient {

    public func listMemories(locationPrefix: String) async throws -> [HarnessMemoryRecord] {
        // moot_memory_list (ARIA v2): file memories are stored in the "Agentic Memory"
        // wing regardless of their location prefix; `room` equals the full location
        // string (not a sub-segment). Strip any leading slashes from the caller's
        // prefix before matching so "/" and "" both return an empty list rather
        // than trapping on an empty parts[0] subscript.
        let normalized = locationPrefix.drop(while: { $0 == "/" })
        let prefix = String(normalized)
        guard !prefix.isEmpty else { return [] }

        // For an exact file location (3+ path components, no trailing slash), supply
        // the full location as the room filter so the server does the match.
        // For a directory prefix (trailing slash), omit room and filter client-side.
        let endsWithSlash = locationPrefix.hasSuffix("/")
        let componentCount = prefix.split(separator: "/").count
        // `limit` is the server maximum (1..200); larger wings page.
        var baseArguments: [String: Any] = ["wing": "Agentic Memory", "limit": 200]
        if !endsWithSlash && componentCount >= 3 {
            baseArguments["room"] = prefix
        }

        // Page through the wing. The server answers `has_more` and `next_cursor`;
        // the next request carries that cursor. A `cursor_stale` or
        // `cursor_expired` refusal means the inventory moved under the cursor:
        // the ids collected so far are discarded and enumeration restarts from
        // the first page, at most `maxRestarts` times. Any other refusal
        // propagates. A cursor already seen fails the whole call with
        // DaemonError.parseError, discarding every id collected so far, so a
        // misbehaving server cannot spin this client forever.
        let maxRestarts = 3
        var restarts = 0
        var ids: [String] = []
        while true {
            do {
                ids = try await enumerateIds(baseArguments: baseArguments)
                break
            } catch DaemonError.refused(let code, _)
                where (code == "cursor_stale" || code == "cursor_expired") && restarts < maxRestarts {
                restarts += 1
            }
        }

        // Client-side prefix filter for directory queries where room was omitted.
        return try await fetchMemoryRecords(ids: ids).filter { $0.location.hasPrefix(prefix) }
    }

    /// One full pass over `moot_memory_list` pages. Returns every distinct id
    /// in server order. A page without `memories` or `has_more` is a parse
    /// error, not an empty page; so is `has_more` true with no `next_cursor`
    /// or with a cursor already used, because the rest of the wing is
    /// unreachable and a partial answer would be reported as the whole wing.
    private func enumerateIds(baseArguments: [String: Any]) async throws -> [String] {
        var ids: [String] = []
        var seenIds = Set<String>()
        var seenCursors = Set<String>()
        var cursor: String? = nil
        while true {
            var arguments = baseArguments
            if let cursor { arguments["cursor"] = cursor }
            guard let result = try await callTool("moot_memory_list", arguments: arguments),
                  let data = dataObject(from: result),
                  let array = data["memories"] as? [[String: Any]],
                  let hasMore = data["has_more"] as? Bool else {
                throw DaemonError.parseError
            }
            // Each list row has: memory_id, fetch, subject?, provenance?
            // Location and content require the moot_memory_get follow-up.
            for item in array {
                guard let memoryId = item["memory_id"] as? String,
                      seenIds.insert(memoryId).inserted else { continue }
                ids.append(memoryId)
            }
            if !hasMore { break }
            // has_more without a fresh cursor cannot be walked. Report it rather
            // than return the pages read so far as the whole wing.
            guard let next = data["next_cursor"] as? String,
                  seenCursors.insert(next).inserted else {
                throw DaemonError.parseError
            }
            cursor = next
        }
        return ids
    }

    /// Fetch full records for `ids` via `moot_memory_get` in batches of 50
    /// (the server's `memory_ids` ceiling), so `ceil(n / 50)` calls. The order
    /// of the returned records follows the server's answer. A batch that
    /// answers fewer records than it was asked for throws
    /// `DaemonError.refused(code: "memory_not_found")` naming the missing ids;
    /// no record is ever dropped silently.
    private func fetchMemoryRecords(ids: [String]) async throws -> [HarnessMemoryRecord] {
        let batchSize = 50
        var records: [HarnessMemoryRecord] = []
        var offset = 0
        while offset < ids.count {
            let chunk = Array(ids[offset..<min(offset + batchSize, ids.count)])
            offset += batchSize
            guard let result = try await callTool("moot_memory_get", arguments: ["memory_ids": chunk]),
                  let data = dataObject(from: result),
                  let memories = data["memories"] as? [[String: Any]] else {
                throw DaemonError.parseError
            }
            var answered = Set<String>()
            for item in memories {
                if let record = parseMemoryRecord(item) {
                    records.append(record)
                    answered.insert(record.id)
                }
            }
            let missing = chunk.filter { !answered.contains($0) }
            guard missing.isEmpty else {
                throw DaemonError.refused(
                    code: "memory_not_found",
                    message: "moot_memory_get answered \(answered.count) of \(chunk.count) ids; missing: \(missing.joined(separator: ","))"
                )
            }
        }
        return records
    }
}
