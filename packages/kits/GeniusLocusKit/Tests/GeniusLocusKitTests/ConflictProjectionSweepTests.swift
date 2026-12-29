// ConflictProjectionSweepTests.swift
//
// DCP M3 — sweep orchestration, Swift leg. The pure-core cases mirror
// rust/src/brain/conflict_projection_sweep/run_sweep_tests.rs one-for-one (F06, planted
// shape, F20 at sweep level, mixed tallies); the estate-level case
// drives the real read seam end-to-end: capture → captureKGFact →
// conflictProjectionSweep, then the accepted-supersession conversion.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

@Suite("Conflict projection sweep — typed proving lane", .serialized)
struct ConflictProjectionSweepTests {
    static func fact(
        _ id: String, _ subject: String, _ object: String, _ source: String
    ) -> KGFact {
        KGFact(
            id: id, subject: subject, predicate: "Employer", object: object,
            sourceDrawerID: source,
            filedAt: Date(timeIntervalSince1970: 1_700_000_000))
    }
}
