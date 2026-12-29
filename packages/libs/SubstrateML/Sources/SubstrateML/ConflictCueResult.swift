// ConflictCueResult.swift
//
// Part of the lexical conflict screen; the overview is in ConflictCue.swift.

import Foundation

/// Result of a pairwise conflict screen: the strongest cue found and a
/// confidence score in [0, 1]. `kind == .none` always carries score 0.
public struct ConflictCueResult: Sendable, Equatable {
    public let kind: ConflictCueKind
    public let score: Float
    public init(kind: ConflictCueKind, score: Float) {
        self.kind = kind
        self.score = score
    }
}
