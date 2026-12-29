// RecallHitFixtures.swift
//
// A GLK recall hit over a test drawer. The other recall fakes each have their
// own file: makeRecallResult, makeRecallStream, fakeFrameRecall, FakeScoring,
// fakeUnionBestResult, fakeHydrated, fakeHybridRecall, scriptRoomNames and
// FakeBranchHandle.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

func makeRecallHit(_ drawer: Drawer, score: Float = 1) -> RecallHit {
    RecallHit(id: drawer.id, drawer: drawer, sources: [], score: .locus(score), explanation: [])
}
