// CrossEncoderEffort.swift
//
// `CrossEncoderEffort` is the server's recall effort level: the pool, head
// and spans each level runs the one profile under (the matched-passage-500
// depth-ceiling study). `low` is the profile's own limits exactly; GeniusLocusKit
// reads the level from the server setting `recall.effort`.

import Foundation

/// The recall effort level: how many candidates the cross-encoder stage
/// takes from the pool, how many of them it scores, and how many spans per
/// candidate it pairs with the query. One re-ranker (the profile) runs at
/// every level; only the depth changes.
///
/// | level  | pool (taken) | head (scored) | spans |
/// |--------|--------------|---------------|-------|
/// | low    | 50           | 30            | 3     |
/// | medium | 100          | 60            | 3     |
/// | high   | 150          | 100           | 3     |
/// | ultra  | 512          | 300           | 3     |
///
/// `low` equals `CrossEncoderProfile.minilmL6` (50 / 30 / 3) and is the
/// level an unset setting means. Ultra's pool is the stage's ceiling (512,
/// GeniusLocusKit `CrossEncoderLimits.poolCeiling`). The raw values are the
/// setting's wire spelling in both ports.
public enum CrossEncoderEffort: String, Sendable, Equatable, Hashable, CaseIterable, Codable {
    case low, medium, high, ultra

    /// Candidates the stage takes from the pool.
    public var pool: Int {
        switch self {
        case .low: return 50
        case .medium: return 100
        case .high: return 150
        case .ultra: return 512
        }
    }

    /// Candidates, from the front of the pool, that are scored.
    public var head: Int {
        switch self {
        case .low: return 30
        case .medium: return 60
        case .high: return 100
        case .ultra: return 300
        }
    }

    /// Spans per scored candidate: three at every level (the profile's).
    public var spans: Int { 3 }

    /// The comma list of the levels, in order, as refusals quote it.
    public static let spelledList = "low, medium, high or ultra"
}
