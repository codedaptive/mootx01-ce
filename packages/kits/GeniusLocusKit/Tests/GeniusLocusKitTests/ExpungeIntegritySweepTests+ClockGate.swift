// ExpungeIntegritySweepTests+ClockGate.swift
//
// ExpungeIntegritySweepTests: the K-379 clock gates, expunge and sweep stamping the
// caller's `now` (suite declared in ExpungeIntegritySweepTests.swift).

import Testing
import Foundation
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

extension ExpungeIntegritySweepTests {

    // MARK: - K-379 clock gates: the removal stamps the caller's `now`

    /// Whole-millisecond epoch value of `date`, as a Double. Compared with `==`, so
    /// no narrowing conversion is involved.
    private func k379EpochMillis(_ date: Date) -> Double {
        (date.timeIntervalSince1970 * 1000).rounded()
    }

    /// The removal instant for the K-379 gates: three hours after `now`, with a
    /// fractional millisecond. It differs from the instant the drawer was indexed
    /// at capture, so a stamp taken from the index instant or from the wall clock
    /// fails the gate.
    private static let k379RemovalInstant = Self.now.addingTimeInterval(3 * 3600 + 0.123)

    /// K-379 clock gate. `expunge(_:_:now:)` stamps exactly the `now` it is given into
    /// the expunged drawer's corpus index-state row, beside the removed bit.
    @Test
    func k379ClockGateExpungeStampsCallerNowOnIndexState() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let drawer = try await kit.capture(
            handle, captureFrame(content: "k379 clock gate expunge probe"), mode: .impatient, now: Self.now)

        let corpus = try #require(
            await kit.corpusKits[handle],
            "a .glk estate must have a registered Corpus")
        let indexedRows = try await corpus.allIndexStates()
        let indexed = try #require(
            indexedRows.first { $0.contentID == drawer.id },
            "precondition: the corpus indexed \(drawer.id) at capture")
        try #require(!indexed.isRemoved, "precondition: \(drawer.id) is live before the expunge")

        _ = try await kit.expunge(
            handle,
            ExpungeFrame(rowID: drawer.id, reason: "k379 clock gate expunge", confirmation: true),
            now: Self.k379RemovalInstant)

        let rowsAfter = try await corpus.allIndexStates()
        let tombstone = try #require(
            rowsAfter.first { $0.contentID == drawer.id },
            "precondition: expunge leaves an index-state row for \(drawer.id)")
        #expect(tombstone.isRemoved, "\(drawer.id) is not tombstoned after expunge")
        #expect(
            k379EpochMillis(tombstone.updatedAt) == k379EpochMillis(Self.k379RemovalInstant),
            "expunge stamped \(k379EpochMillis(tombstone.updatedAt)) ms into \(drawer.id)'s updatedAt; expected the expunge instant \(k379EpochMillis(Self.k379RemovalInstant)) ms")
    }

    /// K-379 clock gate. `runExpungeIntegritySweep(_:now:)` stamps exactly the `now` it
    /// is given into the crash-window row's corpus index-state `updatedAt`, beside the
    /// removed bit. The fixture is S1's crash window.
    @Test
    func k379ClockGateSweepStampsCallerNowOnIndexState() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let drawer = try await kit.capture(
            handle, captureFrame(content: "k379 clock gate sweep probe"), mode: .impatient, now: Self.now)

        // Tombstone WITHOUT sealing any audit (crash-window simulation, as in S1).
        let estate = try await kit.estate(for: handle)
        let _ = try await estate.expungeReturningUnsealedEvent(
            rowID: drawer.id,
            reason: "crash-window-sim-k379",
            confirmation: true,
            now: Self.now
        )

        let corpus = try #require(
            await kit.corpusKits[handle],
            "a .glk estate must have a registered Corpus")
        let indexedRows = try await corpus.allIndexStates()
        let indexed = try #require(
            indexedRows.first { $0.contentID == drawer.id },
            "precondition: the corpus indexed \(drawer.id) at capture")
        try #require(
            !indexed.isRemoved,
            "precondition: the crash window leaves \(drawer.id) live in the corpus")

        let result = try await kit.runExpungeIntegritySweep(handle, now: Self.k379RemovalInstant)
        #expect(
            result.remediatedCount == 1,
            "sweep must remediate the crash-window row; got \(result)")

        let rowsAfter = try await corpus.allIndexStates()
        let tombstone = try #require(
            rowsAfter.first { $0.contentID == drawer.id },
            "precondition: the sweep leaves an index-state row for \(drawer.id)")
        #expect(tombstone.isRemoved, "\(drawer.id) is not tombstoned after the sweep")
        #expect(
            k379EpochMillis(tombstone.updatedAt) == k379EpochMillis(Self.k379RemovalInstant),
            "sweep stamped \(k379EpochMillis(tombstone.updatedAt)) ms into \(drawer.id)'s updatedAt; expected the sweep instant \(k379EpochMillis(Self.k379RemovalInstant)) ms")
    }
}
