import Foundation

// MARK: - MaxSimHit

/// One document's MaxSim result.
///
/// `score` is the integer MaxSim value: Σ_{q ∈ Q}(256 − min_{d ∈ D} hamming(q,d)).
/// Range: [0, 256 × |Q|].
///
/// Results are ordered (score DESC, itemID ASC) per §3.C rule 5.
/// Identical scores are broken by itemID ascending — the smaller itemID wins.
public struct MaxSimHit: Sendable, Equatable {

    /// The document identifier. Matches the itemID key used in the
    /// `documents` dictionary passed to `MaxSimScorer.score`.
    public let itemID: String

    /// Integer MaxSim score. Larger = more relevant.
    ///
    /// Maximum: 256 × |Q| (all query tokens at Hamming distance 0 from a
    /// document token). Minimum: 0 (all query tokens at Hamming distance 256
    /// — bit-inverse — from every document token).
    public let score: Int

    /// Designated initialiser.
    public init(itemID: String, score: Int) {
        self.itemID = itemID
        self.score = score
    }
}
