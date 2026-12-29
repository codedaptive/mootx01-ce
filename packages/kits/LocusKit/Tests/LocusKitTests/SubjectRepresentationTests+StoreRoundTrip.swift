// SubjectRepresentationTests+StoreRoundTrip.swift: the store round-trip tests of SubjectRepresentationTests.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension SubjectRepresentationTests {

    // MARK: - Store round-trip

    @Test("fresh row: all three subject columns read back NULL")
    func freshRowReadsNilSubject() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        let loaded = try await store.getDrawer(id: d.id)
        #expect(loaded?.subject == nil)
        #expect(loaded?.subjectPipelineVersion == nil)
        #expect(loaded?.subjectAt == nil)
    }

    @Test("a capture-time subject round-trips through addDrawer")
    func captureTimeSubjectRoundTrips() async throws {
        // The file_memory verb needs the subject at capture, so the row map must
        // carry it on insert, not only via the setter.
        let (store, url) = try await makeStore()
        let d = Drawer(
            id: TestStorage.tid("scap"),
            content: "Commute plan: switch to the monthly transit pass.",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            subject: "Commute: switch to monthly transit pass.",
            subjectPipelineVersion: "ai-v1",
            subjectAt: t(1_700_000_000))
        try await store.addDrawer(d, now: TestInstant.now)
        let loaded = try await store.getDrawer(id: d.id)
        #expect(loaded?.subject == "Commute: switch to monthly transit pass.")
        #expect(loaded?.subjectPipelineVersion == "ai-v1")
        #expect(loaded?.subjectAt == t(1_700_000_000))
    }

    @Test("setSubjectRepresentation populates all three columns atomically")
    func setSubjectPopulatesAllThree() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)

        let updated = try await store.setSubjectRepresentation(
            drawerId: d.id,
            subject: sampleSubject,
            pipelineVersion: "ai-v1",
            at: t(1_700_000_200))
        #expect(updated == 1)

        let loaded = try await store.getDrawer(id: d.id)
        #expect(loaded?.subject == sampleSubject)
        #expect(loaded?.subjectPipelineVersion == "ai-v1")
        #expect(loaded?.subjectAt == t(1_700_000_200))
    }

    @Test("setSubjectRepresentation replaces a prior subject")
    func setSubjectReplacesPrior() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        _ = try await store.setSubjectRepresentation(
            drawerId: d.id, subject: "First subject line.",
            pipelineVersion: "ai-v1", at: t(1_700_000_200))
        _ = try await store.setSubjectRepresentation(
            drawerId: d.id, subject: "Second subject line, regenerated.",
            pipelineVersion: "minillm-v1", at: t(1_700_000_300))
        let loaded = try await store.getDrawer(id: d.id)
        #expect(loaded?.subject == "Second subject line, regenerated.")
        #expect(loaded?.subjectPipelineVersion == "minillm-v1")
        #expect(loaded?.subjectAt == t(1_700_000_300))
    }

    @Test("setSubjectRepresentation on an unknown id updates zero rows")
    func setSubjectUnknownID() async throws {
        let (store, url) = try await makeStore()
        let updated = try await store.setSubjectRepresentation(
            drawerId: "99999999-9999-4999-8999-999999999999",
            subject: "x-marks-the-spot subject", pipelineVersion: "ai-v1",
            at: t(1_700_000_200))
        #expect(updated == 0)
    }

    @Test("the 120-character length contract is enforced at the boundary")
    func lengthContractEnforced() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        let oversize = String(repeating: "x", count: DrawerStore.subjectLengthContract + 1)
        await #expect(throws: LocusKitError.self) {
            _ = try await store.setSubjectRepresentation(
                drawerId: d.id, subject: oversize,
                pipelineVersion: "ai-v1", at: t(1_700_000_200))
        }
        // Exactly at the contract: accepted.
        let exact = String(repeating: "y", count: DrawerStore.subjectLengthContract)
        let updated = try await store.setSubjectRepresentation(
            drawerId: d.id, subject: exact,
            pipelineVersion: "ai-v1", at: t(1_700_000_201))
        #expect(updated == 1)
    }
}
