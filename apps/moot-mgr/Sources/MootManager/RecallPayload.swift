// RecallPayload.swift
//
// The body of `GET /api/lane/recall` (MOOT_MGR_SPEC §17, feature 4), read from
// a `moot_memory_search` result. Only the fields below pass through; every
// other key the daemon sends is dropped.

import Foundation

/// The recall rows and the estate's verbatim reply.
struct RecallPayload: Encodable, Equatable {
    let reply: String
    let results: [Row]

    /// One result row. The daemon's snake_case keys are read; the camelCase
    /// names are written.
    struct Row: Codable, Equatable {
        let memoryId: String
        let eventTime: String
        let score: Double
        let subject: String?
        let excerpt: String?
        let context: String?
        let provenance: String?
    }

    /// Nil unless `data` is an object whose `results` is an array of rows, each
    /// with `memory_id` and `event_time` as strings and `score` as a number.
    init?(data: Data, reply: String) {
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        guard let wire = try? decoder.decode(Wire.self, from: data) else { return nil }
        results = wire.results
        self.reply = reply
    }

    private struct Wire: Decodable {
        let results: [Row]
    }
}
