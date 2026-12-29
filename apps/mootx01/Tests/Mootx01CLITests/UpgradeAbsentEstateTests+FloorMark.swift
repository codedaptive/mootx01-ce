// UpgradeAbsentEstateTests+FloorMark.swift
//
// The upgrade absent estate suite's floor-mark twin: a stored whole floor without a
// source is marked once through the real entry, and a second run writes nothing.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeAbsentEstateTests {
    /// Item 6 twin, through the real estate-only entry: a stored whole floor (bit 17 set, bit 36
    /// clear) on an active fact whose source ID is empty, or names no drawer, gains bit 36 and
    /// nothing else, with one re-grade event; an already-marked fact and a fact whose present
    /// source leaves no work are not written. The transcript counts the two marks. A second run
    /// writes nothing and prints the no-work line. The stored floor and the held access are
    /// distinct values (the Rust twin's vectors), and the floor field is asserted to survive
    /// exactly, so a mark that rewrote the floor from the access fails.
    /// Evidence boundary: the per-fact rows (adjective and operational bitmaps, which hold every
    /// access field and the floor), their re-grade audit events, and the step's counts through
    /// the transcript. It is not a byte-identical database proof.
    /// The fixture provisions a plaintext estate, and the route runs its whole estate step chain twice.
    @Test func upgradeMarksStoredWholeFloorWithoutSourceOnce() async throws {
        let scratch = try Scratch(posture: .plaintext)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        try await Self.firstOpen(scratch.record, encryption: .plaintext)
        try await Self.seedFloorFacts(scratch.record)
        let seeded = try await Self.floorFactStates(scratch.record)
        try #require(seeded.count == FloorFacts.all.count && seeded.values.allSatisfy { $0.adjective >= 0 && $0.regradeEvents == 0 })
        // Setup: the stored floor and the held access are distinct values, so a mark that
        // re-derived the floor from the access, or copied the access into it, would show.
        try #require(FloorFacts.storedFloor != FloorFacts.heldAccess)
        for id in [FloorFacts.emptySource, FloorFacts.absentSource] {
            let before = try #require(seeded[id])
            try #require(before.adjective & FloorFacts.accessFields == FloorFacts.heldAccess, "setup: \(id) holds the held access")
            try #require(FloorFacts.floorAccess(before.operational) == FloorFacts.storedFloor, "setup: \(id) stores the floor")
        }

        let first = try await Self.runCapturingStdout(Provider())
        #expect(first.thrown == nil, "got \(String(describing: first.thrown)); stdout: \(first.stdout)")
        let afterFirst = try await Self.floorFactStates(scratch.record)
        for id in [FloorFacts.emptySource, FloorFacts.absentSource] {
            let before = try #require(seeded[id])
            #expect(afterFirst[id] == FactState(adjective: before.adjective,
                                                operational: before.operational | KGFact.accessFloorPerFieldMask,
                                                regradeEvents: 1),
                    "\(id): only bit 36 is added, with one re-grade event; got \(String(describing: afterFirst[id]))")
            let operational = afterFirst[id]?.operational ?? -1
            #expect(FloorFacts.floorAccess(operational) == FloorFacts.storedFloor,
                    "\(id): the stored floor field survives exactly; got \(FloorFacts.floorAccess(operational))")
            #expect(FloorFacts.floorAccess(operational) != (afterFirst[id]?.adjective ?? -1) & FloorFacts.accessFields,
                    "\(id): the stored floor is not the held access")
        }
        for id in [FloorFacts.alreadyMarked, FloorFacts.currentFloor] {
            #expect(afterFirst[id] == seeded[id], "\(id) has no work; got \(String(describing: afterFirst[id]))")
        }
        #expect(first.stdout.contains("  ✓ active-fact re-grade: 2 fact(s) re-graded: each raised to the stricter of its own access and its source's, its filed-access floor recorded, or, where its source is empty or absent, its stored whole floor kept and marked\n"),
                "stdout: \(first.stdout)")

        let second = try await Self.runCapturingStdout(Provider())
        #expect(second.thrown == nil, "got \(String(describing: second.thrown)); stdout: \(second.stdout)")
        #expect(try await Self.floorFactStates(scratch.record) == afterFirst, "a second run writes nothing")
        #expect(second.stdout.contains("  ✓ active, pending and contested facts: none laxer than their source, no floor to record\n"),
                "stdout: \(second.stdout)")
    }
}
#endif
