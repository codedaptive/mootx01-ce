// ProposalReviewListPayload.swift
//
// The body of `GET /api/lane/proposals` (MOOT_MGR_SPEC §17, feature 14), read
// from a `moot_connection_proposals` result. Only the fields below pass
// through; the tool's reply text and every other key are dropped.

import Foundation

/// The proposed connections awaiting review, and whether the list is known to
/// be whole.
struct ProposalReviewListPayload: Encodable, Equatable {
    let edges: [Edge]
    let complete: Bool

    /// One proposed edge. The daemon's snake_case keys are read; the camelCase
    /// names are written.
    struct Edge: Codable, Equatable {
        let tunnelId: String
        let kind: String
        let lifecycle: String
        let fromId: String?
        let toId: String?
    }

    /// Nil unless `data`'s `edges` is an array of edges, each with `tunnel_id`,
    /// `kind` and `lifecycle` as strings. `complete` is true only when the
    /// daemon sent fewer edges than `ProposalReviewListArguments.limit`: it
    /// marks no cut, so a list that reaches the limit may have been cut.
    init?(data: Data, reply: String) {
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        guard let wire = try? decoder.decode(Wire.self, from: data) else { return nil }
        edges = wire.edges
        complete = wire.edges.count < ProposalReviewListArguments.limit
    }

    private struct Wire: Decodable {
        let edges: [Edge]
    }
}
