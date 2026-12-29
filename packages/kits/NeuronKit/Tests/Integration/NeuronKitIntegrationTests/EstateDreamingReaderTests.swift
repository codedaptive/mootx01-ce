import Foundation
import Testing
import GeniusLocusKit
// LocusKit imported for OwnerCredentials and Drawer construction helpers.
// This file does not reference ProposeFrame by name so the GeniusLocusKit /
// LocusKit ProposeFrame ambiguity does not arise here.
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import NeuronKit

/// One live-estate test validates repeated drains of an unmounted empty queue;
/// GeniusLocusKit's DreamingQueueTests.swift covers dreaming enqueue and drain.
@Suite("EstateDreamingReader — production adapter integration")
struct EstateDreamingReaderTests {

    // MARK: - Infrastructure

    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dreaming-reader-test")
        // In-memory estate: create the schema first, then open via the GLK coordinator.
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        return (kit, handle)
    }

    // MARK: - § 1  drainDreamingWindow — live-estate round trip

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // One dreaming-reader round trip drains a live estate's empty queue twice.
    @Test("drainDreamingWindow drain-once semantics: second call returns empty")
    func drainDreamingWindowDrainOnce() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()
            let reader = EstateDreamingReader(handle: handle, kit: kit)
            // First drain: empty (no recall fired).
            let first = try await reader.drainDreamingWindow()
            #expect(first.isEmpty)
            // Second drain: also empty (idempotent on empty queue).
            let second = try await reader.drainDreamingWindow()
            #expect(second.isEmpty, "repeated drain on empty queue returns empty")
        }
    }
}
