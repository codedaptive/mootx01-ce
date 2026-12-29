// One scanner match: code-point start and end, and captured groups.

import Foundation

// MARK: - MatchResult

/// A single scanner match: start/end code-point positions and captured groups.
///
/// Mirrors the `(start, end, groups)` triple that gen_scanner_vectors.py
/// records for each `finditer` match.
///
/// - `start`: inclusive code-point index of the match start.
/// - `end`: exclusive code-point index of the match end.
/// - `groups`: captured-group strings in declaration order; `nil` when a
///   group did not participate in the match (Python `None`).
public struct MatchResult: Sendable, Equatable {
    public let start: Int
    public let end: Int
    public let groups: [String?]

    public init(start: Int, end: Int, groups: [String?]) {
        self.start = start
        self.end = end
        self.groups = groups
    }
}
