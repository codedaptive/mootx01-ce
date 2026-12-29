// fakeFrameRecall.swift
//
// A fake of GLK `recall(_:_:)` for a frame over a fixed set of rows.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// What GLK `recall(_:_:)` returns for `frame` over an estate holding `rows`.
/// The frame's content and id filters apply: `contentMatches` is the
/// case-insensitive containment of LocusKit's content tier, and `all`/`any`
/// compose them. Every bitmap filter passes, because the fixtures' drawers
/// are unconfirmed, active and normal, which is what the tests' filters admit.
/// Rows come in the frame's ordering, cut at `frame.limit`, and hydrated at
/// the frame's level (`fakeHydrated`).
func fakeFrameRecall(_ rows: [Drawer], _ frame: LocusKit.RecallFrame) -> [Drawer] {
    let admitted = fakeAdmitted(rows, frame)
    return fakeHydrated(frame.limit.map { Array(admitted.prefix($0)) } ?? admitted, frame.hydrationLevel)
}
