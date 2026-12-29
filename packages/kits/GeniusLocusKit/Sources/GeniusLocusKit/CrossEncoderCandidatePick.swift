// CrossEncoderCandidatePick.swift — GeniusLocusKit
//
// The candidate_pick recall setting's values (RecallSettings.swift).
//
import CorpusKit
import Foundation

/// How the cross-encoder stage takes its pool from the candidate buffer.
public enum CrossEncoderCandidatePick: String, Sendable, Equatable, Hashable, CaseIterable {
    /// The frame-admissible rows by the buffer's raw score (`final` before
    /// normalisation), higher first, ties by id ascending (the Ranker's
    /// rule). The default.
    case score
    /// The frame-admissible rows by each row's best rank in any lane, ties
    /// by id ascending: rank 1 of every lane, then rank 2, and so on.
    case legacy

    /// The values, as refusals quote them.
    public static let spelledList = "score or legacy"
}
