// CorpusContentSource+Defaults.swift
//
// Default limited ID listing and N-serial batch record resolution.

import Foundation

public extension CorpusContentSource {
    func activeContentIDs(limit: Int) async throws -> [CorpusContentID] {
        Array(try await activeContentIDs().prefix(max(0, limit)))
    }
    /// Default N-serial fallback. Implementations backed by a SQL store
    /// should override with a single WHERE…IN query.
    func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord] {
        var result: [CorpusContentID: CorpusContentRecord] = [:]
        for id in ids {
            if let record = try await record(for: id) {
                result[id] = record
            }
        }
        return result
    }
}
