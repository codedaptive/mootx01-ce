// ContradictionsPayload.swift
//
// The body of `GET /api/lane/contradictions` (MOOT_MGR_SPEC §17, feature 12),
// read from a `moot_lens_contradiction` result. Only the fields below pass
// through; the tool's reply text and every other key are dropped.

import Foundation

/// The contradicts edges (active and proposed), the conflicting fact groups,
/// and the lens's own totals and withheld counts.
struct ContradictionsPayload: Encodable, Equatable {
    let tunnels: [Tunnel]
    let conflictingFacts: [ConflictingFact]
    let totalContradictionCount: Int
    let totalConflictingFactGroupCount: Int
    let withheldContradictionCount: Int
    let withheldConflictingFactGroupCount: Int

    /// One contradicts edge.
    struct Tunnel: Codable, Equatable {
        let id: String
        let lifecycle: String
        let sourceDrawerId: String?
        let targetDrawerId: String?
    }

    /// One subject and predicate with more than one object.
    struct ConflictingFact: Codable, Equatable {
        let subject: String
        let predicate: String
        let objects: [String]
    }

    /// Nil unless `data` carries both lists and all four counts, with each edge's
    /// `id` and `lifecycle` and each group's fields present and of their type.
    init?(data: Data, reply: String) {
        guard let wire = try? JSONDecoder().decode(Wire.self, from: data) else { return nil }
        tunnels = wire.contradictsTunnels
        conflictingFacts = wire.conflictingFacts
        totalContradictionCount = wire.totalContradictionCount
        totalConflictingFactGroupCount = wire.totalConflictingFactGroupCount
        withheldContradictionCount = wire.withheldContradictionCount
        withheldConflictingFactGroupCount = wire.withheldConflictingFactGroupCount
    }

    private struct Wire: Decodable {
        let contradictsTunnels: [Tunnel]
        let conflictingFacts: [ConflictingFact]
        let totalContradictionCount: Int
        let totalConflictingFactGroupCount: Int
        let withheldContradictionCount: Int
        let withheldConflictingFactGroupCount: Int
    }
}
