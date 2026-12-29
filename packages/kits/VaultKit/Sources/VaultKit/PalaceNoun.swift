import Foundation

/// Which mootx01 noun a ``PalaceItem`` carries. Drives the mapper's choice of
/// MemPalace tool, the response parser, the verify strategy, and the report's
/// per-noun counts.
public enum PalaceNoun: String, Sendable, CaseIterable, Codable, Equatable {
    case drawer
    case tunnel
    case kgFact
    case diaryEntry
}
