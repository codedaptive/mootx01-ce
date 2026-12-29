// SubjectRepresentationTests+NullOnContentWrite.swift: the NULL-on-content-write tests of SubjectRepresentationTests.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension SubjectRepresentationTests {

    // MARK: - NULL-on-content-write (regeneration trigger + erasure scrub)

    @Test("expungeGated clears the subject columns with the content")
    func expungeClearsSubject() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        _ = try await store.setSubjectRepresentation(
            drawerId: d.id, subject: "Derived subject line.",
            pipelineVersion: "ai-v1", at: t(1_700_000_200))

        _ = try await store.expungeGated(
            drawerId: d.id, changedBy: "test",
            reason: "erasure scrub covers derived subject",
            now: t(1_700_000_500))

        let after = try await store.getDrawer(id: d.id)
        #expect(after?.content == "")
        // The subject is content-derived text: it must not outlive the
        // erased content.
        #expect(after?.subject == nil)
        #expect(after?.subjectPipelineVersion == nil)
        #expect(after?.subjectAt == nil)
    }

    @Test("updateDatasetContent clears the subject columns (edit trigger)")
    func datasetContentUpdateClearsSubject() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        _ = try await store.setSubjectRepresentation(
            drawerId: d.id, subject: "Stale subject line.",
            pipelineVersion: "ai-v1", at: t(1_700_000_200))

        _ = try await store.updateDatasetContent(
            drawerId: d.id, content: "{\"patched\":true}", now: TestInstant.now)

        let after = try await store.getDrawer(id: d.id)
        #expect(after?.content == "{\"patched\":true}")
        // Content changed in place → subject is stale → NULL is the
        // regeneration trigger (no staleness flag, no Bool).
        #expect(after?.subject == nil)
        #expect(after?.subjectPipelineVersion == nil)
        #expect(after?.subjectAt == nil)
    }
}
