// FactExtractionDutyTests+GuardedRow.swift
// FactExtractionDutyTests: the guarded-row publication retry (suite declared in FactExtractionDutyTests.swift).

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    // MARK: - The guarded-row retry (`FactDerivationAdapter.publishingAgainstGuardedRow`)

    private func guardedRowFixture(_ owner: String) async throws
        -> (GeniusLocusKit, EstateHandle, Drawer, DrawerStore, any Storage, DerivationStore) {
        let (kit, handle) = try await openEstate(owner: owner)
        let drawer = try await capture(kit, handle, content: "Jack's birthday is June 20th.")
        let storage = try #require(await kit.storages[handle])
        return (kit, handle, drawer, try await DrawerStore(storage: storage, now: now), storage, DerivationStore(storage: storage))
    }

    /// A refused attempt: the closure saw `verdict` and the store threw.
    private struct Declined: Error {}

    @Test("a re-grade landing between a state-moved attempt and the re-read is refused, not published")
    func guardedRowRetryRefusesAnAccessChangeBetweenAttempts() async throws {
        let (kit, handle, drawer, store, _, derivations) = try await guardedRowFixture("guarded-row-regrade")
        let attempts = Tally()
        await #expect(throws: FactPublicationRefusal.sourceChangedDuringExtraction) {
            _ = try await FactDerivationAdapter.publishingAgainstGuardedRow(store: store, derivations: derivations, source: drawer) { _, verdict in
                await attempts.record()
                verdict.set(.stateMoved)
                try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctSensitivity(.elevated)), now: now)
                throw Declined()
            }
        }
        #expect(await attempts.count == 1, "no attempt runs against the re-graded row")
    }

    @Test("a content edit landing between attempts skips the source (nil), as a stale-source predicate miss does")
    func guardedRowRetrySkipsAContentEditBetweenAttempts() async throws {
        let (_, _, drawer, store, storage, derivations) = try await guardedRowFixture("guarded-row-edit")
        let attempts = Tally()
        let published = try await FactDerivationAdapter.publishingAgainstGuardedRow(store: store, derivations: derivations, source: drawer) { _, verdict in
            await attempts.record()
            verdict.set(.stateMoved)
            _ = try await storage.rowStore.update(table: "drawers", values: ["content": .text("Jack's birthday is June 21st.")],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
            throw Declined()
        }
        #expect(published == nil)
        #expect(await attempts.count == 1)
    }

    @Test("a source missing at the re-read skips (nil)")
    func guardedRowRetrySkipsAMissingSource() async throws {
        let (_, _, drawer, _, _, _) = try await guardedRowFixture("guarded-row-source")
        let (_, _, _, otherStore, _, otherDerivations) = try await guardedRowFixture("guarded-row-other")
        let attempts = Tally()
        let published = try await FactDerivationAdapter.publishingAgainstGuardedRow(store: otherStore, derivations: otherDerivations, source: drawer) { _, verdict in
            await attempts.record(); verdict.set(.stateMoved); throw Declined()
        }
        #expect(published == nil)
        #expect(await attempts.count == 1)
    }

    @Test("a state field that keeps moving is refused after three attempts")
    func guardedRowRetryIsBounded() async throws {
        let (_, _, drawer, store, _, derivations) = try await guardedRowFixture("guarded-row-bound")
        let attempts = Tally()
        await #expect(throws: FactPublicationRefusal.sourceChangedDuringExtraction) {
            _ = try await FactDerivationAdapter.publishingAgainstGuardedRow(store: store, derivations: derivations, source: drawer) { _, verdict in
                await attempts.record(); verdict.set(.stateMoved); throw Declined()
            }
        }
        #expect(await attempts.count == 3 && FactDerivationAdapter.stateMoveAttempts == 3)
    }

    @Test("a state-only move re-stages from the re-read row, which carries the new state")
    func guardedRowRetryRestagesFromTheFreshRow() async throws {
        let (kit, handle, drawer, store, _, derivations) = try await guardedRowFixture("guarded-row-state")
        let seen = Tally()
        let published = try await FactDerivationAdapter.publishingAgainstGuardedRow(store: store, derivations: derivations, source: drawer) { current, verdict in
            if await seen.record(current.state) == 1 {
                try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .contest), now: now)
                verdict.set(.stateMoved); throw Declined()
            }
            return 7
        }
        #expect(published == 7)
        #expect(await seen.states == [.active, .contested])
    }

    @Test("an error the guard did not cause is rethrown unchanged")
    func guardedRowRetryRethrowsOtherErrors() async throws {
        let (_, _, drawer, store, _, derivations) = try await guardedRowFixture("guarded-row-other-error")
        await #expect(throws: Declined.self) {
            _ = try await FactDerivationAdapter.publishingAgainstGuardedRow(store: store, derivations: derivations, source: drawer) { _, _ in throw Declined() }
        }
    }
}
