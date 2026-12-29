// MiniLLMSubjectProducerValidationTests.swift
//
// The Apple subject rider's live tests: they run the real on-device model,
// so they are validation tests, not unit tests (rule 11). Each is gated on
// the model's availability and skips, with the reason, where the model
// cannot answer; the register gate (not byte-pinning) carries contract
// conformance when they run. The deterministic tests are in
// GeniusLocusKitTests' MiniLLMSubjectProducerTests.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

#if canImport(FoundationModels)

@Suite("MiniLLM subject rider — Apple producer, live model")
struct MiniLLMSubjectProducerValidationTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    /// LIVE on-device model test — fills a fixture estate's NULL rows
    /// with contract-conformant subjects. Skipped, with the reason, when the
    /// model is not available on this machine: either FoundationModels reports
    /// the system model unavailable before the test starts, or the model
    /// reports available and then reports a matching service-unavailable error
    /// at inference time (e.g. assets are not installed). Other failures,
    /// including a subject that breaks the register, still fail the test.
    @Test(.enabled(if: miniLLMModelAvailable,
                   "Apple FoundationModels on-device model is unavailable on this machine"))
    func liveRiderFillsNullRowsWithConformantSubjects() async throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26 FoundationModels APIs")
        }
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: "minillm-live")
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: Self.captureNow)
        let handle = try await kit.open(
            storage: storage, owner: creds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.captureNow)
        defer { Task { try? await kit.close(handle) } }
        let estate = try await kit.estate(for: handle)

        // ai-v1 row that must remain untouched + two NULL rows.
        let aiFrame = CaptureFrame(
            content: "The staging deploy gate now requires two approvals.",
            channel: .typed, room: "minillm-tests",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "minillm-tests", embeddingModelID: "test-model-v1",
            subject: "Staging deploy gate requires two approvals.")
        let aiDrawer = try await kit.capture(handle, aiFrame, now: Self.captureNow)
        for (i, content) in [
            "The quarterly planning meeting moved from Tuesday to Thursday this sprint.",
            "Sarah owns sending the updated calendar invites before Monday morning.",
        ].enumerated() {
            let f = CaptureFrame(
                content: content, channel: .typed, room: "minillm-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "minillm-tests", embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, f, now: Self.captureNow.addingTimeInterval(TimeInterval(i + 1)))
        }

        try await kit.enableAppleSubjectRider(for: handle)
        let report: SubjectBackfillReport
        do {
            report = try await kit.subjectBackfillSweep(handle, batchLimit: 10, now: Date())
        } catch let SubjectProducerError.unavailable(reason)
            where reason.contains("FoundationModels.LanguageModelError") || reason.contains("assetsUnavailable") {
            // The machine, not the behaviour under test: FoundationModels
            // reports its model or its assets unavailable at inference time.
            // Report the test as skipped with that reason. Other service-moment
            // `.unavailable` errors still fail; the catch-all refuses instead.
            try Test.cancel("Apple FoundationModels could not answer on this machine: \(reason)")
        }
        // The register gate is the conformance arbiter: whatever was
        // written passed it; an inadmissible answer was marked refused (a
        // flaky model must never store junk). At least the drain must be observable.
        #expect(report.written + report.skippedInadmissible + report.refused == 2)
        let after = try await estate.allDrawers()
        for d in after where d.subjectPipelineVersion == DrawerStore.subjectPipelineMiniLLMV1 {
            #expect(SubjectRegister.violations(d.subject ?? "").isEmpty,
                    "stored rider subject must satisfy the register: \(d.subject ?? "")")
        }
        let ai = after.first { $0.id == aiDrawer.id }
        #expect(ai?.subjectPipelineVersion == "ai-v1", "ai-v1 must be untouched")
        // Drain lane reports the sweep's aftermath.
        let drains = try await kit.drainStatuses(handle, now: Date())
        let lane = drains.first { $0.name == DrainStatus.subjectBackfillName }
        #expect(lane != nil)
        #expect(lane?.pending == report.remainingDebt)
    }

    /// Short technical drawers (identifiers, formulas, DDL) through the live
    /// on-device model: every one gets a subject the register admits after
    /// the sweep's word-boundary cut, or is refused, so the subject-backfill
    /// lane settles on them (an answer that still breaks the register after
    /// the cut fails this probe; the sweep would mark it refused).
    /// `MOOT_SUBJECT_PROBE_CONTENTS` names a JSON array of `{"content": ...}`
    /// rows; each content's subject or refusal is printed.
    @Test(.enabled(if: miniLLMModelAvailable && ProcessInfo.processInfo.environment["MOOT_SUBJECT_PROBE_CONTENTS"] != nil,
                   "set MOOT_SUBJECT_PROBE_CONTENTS on a machine with the on-device model"))
    func liveProducerAdmitsEveryProbeContent() async throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26 FoundationModels APIs")
        }
        struct Row: Decodable { let content: String }
        let path = ProcessInfo.processInfo.environment["MOOT_SUBJECT_PROBE_CONTENTS"]!
        let rows = try JSONDecoder().decode([Row].self, from: Data(contentsOf: URL(fileURLWithPath: path)))
        let producer = MiniLLMSubjectProducer()
        var inadmissible = 0
        for row in rows {
            let subject: String
            do { subject = try await producer.subject(forContent: row.content) }
            catch SubjectProducerError.refused(let reason) { print("subject-probe refused=\(reason)"); continue }
            // The sweep cuts an over-length answer before the register sees it.
            let cut = GeniusLocusKit.subjectCutToContract(subject)
            let violations = SubjectRegister.violations(cut)
            if !violations.isEmpty { inadmissible += 1 }
            print("subject-probe answer=\(subject.count) count=\(cut.count) violations=\(violations) subject=\(cut)")
        }
        #expect(inadmissible == 0, "\(inadmissible) of \(rows.count) subjects break the register")
    }
}
#endif
