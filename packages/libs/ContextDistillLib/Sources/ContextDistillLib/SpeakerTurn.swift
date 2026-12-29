// Intent-atom layer (distill_plus_converter.py): one speaker turn.

import Foundation

// MARK: - SpeakerTurn

/// One contiguous speaker turn parsed from a dialogue record.
///
/// Mirrors the Python ``SpeakerTurn`` frozen dataclass.
public struct SpeakerTurn: Sendable, Equatable {

    /// Code-point offset of the first character of this turn's opening line.
    public let start: Int

    /// Code-point offset where this turn ends (exclusive).
    public let end: Int

    /// Code-point offset just past the first-line newline.
    public let firstLineEnd: Int

    /// Code-point offset where the body begins (after ``Speaker:``).
    public let bodyStart: Int

    /// Casefolded speaker name extracted from the turn's opening label.
    public let speaker: String

    public init(start: Int, end: Int, firstLineEnd: Int, bodyStart: Int, speaker: String) {
        self.start = start
        self.end = end
        self.firstLineEnd = firstLineEnd
        self.bodyStart = bodyStart
        self.speaker = speaker
    }
}
