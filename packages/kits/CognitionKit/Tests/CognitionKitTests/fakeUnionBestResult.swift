// fakeUnionBestResult.swift
//
// A fake of GLK `recall(_:_:)` for a `.unionBest` request over fixed rows.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// GLK `recall(_:_:)` for a `.unionBest` request over an estate holding
/// `rows` with `scoring`'s providers (with no query, the frame-admitted rows),
/// cut at the request's limit and hydrated at the frame's level. Fused scores
/// fall with rank, 1 / (61 + rank), so every hit's score is distinct.
func fakeUnionBestResult(
    _ rows: [Drawer], _ request: GLKRecallRequest, scoring: FakeScoring
) -> GLKRecallResult {
    let hits = fakeHydrated(
        Array(fakeScoredRows(rows, request.frame, query: request.queryText ?? "", scoring: scoring)
            .prefix(request.limit)),
        request.frame.hydrationLevel)
        .enumerated().map { rank, drawer in makeRecallHit(drawer, score: 1 / Float(61 + rank)) }
    return makeRecallResult(request: request, hits: hits)
}
