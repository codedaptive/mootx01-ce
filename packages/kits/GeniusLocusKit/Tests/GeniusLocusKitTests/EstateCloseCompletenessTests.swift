// EstateCloseCompletenessTests.swift
//
// Estate-close registry completeness. The reopen regression test is the twin
// of `rust/tests/estate_close_completeness.rs`.
//
// Two jobs, in order of how durable they are.
//
// 1. REGRESSION. `reopenDoesNotResurrectSubjectProducer` is the regression test
//    for Codex finding `6ed2ab30948481919f147fae496f55b1`. It fails against
//    pre-fix code: `close` did not clear `subjectProducers`, and an
//    `EstateHandle` is equal across reopens of the same estate (its
//    `estateUUID` comes from the manifest, so estate identity belongs to the
//    substrate rather than to the open), so reopening resolved the stale
//    producer, rendered the `subject_backfill` drain lane as live, and let
//    `subjectBackfillSweep` — which authorises on map presence alone — hand
//    full `drawer.content` to a producer nobody had re-registered.
//
// 2. COMPLETENESS. `closeClearsEveryPerEstateRegistry` asserts that NO
//    per-estate registry holds an entry for the handle after close. It is
//    structural: `residentRegistries(for:)` reflects over the actor's stored
//    properties and selects `[EstateHandle: …]` dictionaries, so a registry
//    added in a later change is covered with no edit to this file. The
//    generalisable defect was never the one missing line — it was that nothing
//    enforced close-path completeness, so every registry added since had been
//    one act of memory away from leaking. Four had.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// MARK: - Fixtures

/// Deterministic stub: derives a valid register subject from the content's
/// first line. Output text is a fixture, never a model claim.
private struct StubProducer: SubjectProducer {
    let pipelineVersion = "close-completeness-stub-v1"
    func subject(forContent content: String) async throws -> String {
        String(content.split(separator: "\n").first.map(String.init)!.prefix(120))
    }
}

/// Constant-score accelerator stubs. The values are irrelevant — these exist
/// only so the registries are non-empty before close.
private struct StubGraphCache: GraphCache {
    func graphScore(for drawerID: String) -> Float { 0.5 }
}

private struct StubPreferenceStore: PreferenceStore {
    func preferenceScore(for drawerID: String) -> Float { 0.25 }
}

@Suite("Estate close — per-estate registry completeness", .serialized)
struct EstateCloseCompletenessTests {

    /// Fixed epoch so nothing in the suite reads a wall clock (determinism I-6).
    private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    /// Create an estate over a storage the caller keeps, so the SAME backing
    /// storage can be reopened into the SAME kit after close.
    ///
    /// Both halves of that matter. The kit must be the same instance because
    /// the stale entry lives on the kit's registries — a test that mints a
    /// fresh `GeniusLocusKit` for the second open throws the evidence away and
    /// passes against pre-fix code. The storage must be the same because the
    /// manifest is what carries `estateUUID`, and an equal handle is the
    /// precondition for the whole finding.
    private func makeEstate(
        owner: String
    ) async throws -> (GeniusLocusKit, any Storage, OwnerCredentials) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: t0)
        return (kit, storage, creds)
    }

    private func open(
        _ kit: GeniusLocusKit, _ storage: any Storage, _ creds: OwnerCredentials
    ) async throws -> EstateHandle {
        try await kit.open(
            storage: storage, owner: creds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: t0)
    }

    private func seedDebt(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, count: Int
    ) async throws {
        for i in 1...count {
            let frame = CaptureFrame(
                content: "Debt row number \(i) awaiting a subject.",
                channel: .typed,
                room: "close-completeness",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "close-completeness-tests",
                embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, frame, now: t0.addingTimeInterval(TimeInterval(i)))
        }
    }

    // MARK: - 1. Regression: the reported finding

    @Test("reopen does not resurrect the subject producer")
    func reopenDoesNotResurrectSubjectProducer() async throws {
        let (kit, storage, creds) = try await makeEstate(owner: "reopen-rider")
        let handle = try await open(kit, storage, creds)
        try await seedDebt(kit, handle, count: 3)

        // Register the rider; the lane goes live for this open.
        try await kit.registerSubjectProducer(StubProducer(), for: handle)
        #expect(await kit.subjectProducerPipeline(for: handle)
                == "close-completeness-stub-v1",
                "precondition: the rider must be registered before close")

        try await kit.close(handle)

        // Reopen the same storage into the same kit. The handle is equal
        // across reopens by design — that stability is load-bearing and is NOT
        // what the close path changes.
        let reopened = try await open(kit, storage, creds)
        #expect(reopened == handle,
                "precondition for the whole finding: handles are equal across reopens")

        // The rider must be gone. Pre-fix this returned the stub's version.
        #expect(await kit.subjectProducerPipeline(for: reopened) == nil,
                "close must not leave a subject producer resolvable on the reopened handle")

        // The sweep refuses rather than handing drawer content to a producer
        // the caller never re-registered.
        await #expect(throws: GeniusLocusKitError.self) {
            _ = try await kit.subjectBackfillSweep(reopened, now: t0)
        }

        // And the drain lane is dark again — barrier safety: the benchmarker
        // gates unknown lanes, so a lane rendering as live is itself the damage.
        let drains = try await kit.drainStatuses(reopened, now: t0)
        #expect(!drains.contains { $0.name == DrainStatus.subjectBackfillName },
                "subject_backfill lane must be dark on the reopened handle: \(drains)")

        try await kit.close(reopened)
    }

    // MARK: - 2. Durable: close-path completeness

    @Test("close clears every per-estate registry for the handle")
    func closeClearsEveryPerEstateRegistry() async throws {
        let (kit, storage, creds) = try await makeEstate(owner: "completeness")
        let handle = try await open(kit, storage, creds)

        // Guard the reflection scanner itself. If the stored-property shape
        // ever drifts far enough that reflection finds nothing, the emptiness
        // assertion below would pass vacuously and the enforcement would be
        // silently gone. 21 registries are declared at schema 19.
        let declared = await kit.declaredRegistryNames()
        let driftMessage = """
            reflection found only \(declared.count) per-estate registries — the \
            audit has drifted from the declaration block: \(declared)
            """
        #expect(declared.count >= 21, Comment(rawValue: driftMessage))

        // Populate every registry this test can reach through public API.
        // `open` itself has already populated registry, storages, mountStates.
        try await kit.registerSubjectProducer(StubProducer(), for: handle)
        await kit.registerGraphCache(StubGraphCache(), for: handle)
        await kit.registerPreferenceStore(StubPreferenceStore(), for: handle)
        // Minting the standing-signal scheduler is what populates `schedulers`.
        _ = try await kit.registerStandingSignal(
            SignalSpec(
                name: "close-completeness-signal",
                trigger: .interval(seconds: 30),
                emit: { _ in [] }),
            in: handle,
            now: t0)
        // F1/F9 regression: `dutyLimitsByHandle` and `dutyQueued` are
        // per-estate registries exactly like the others above, populated
        // through their own public API and never cleared by pre-fix `close`.
        await kit.configureDutyLimits(DutyLimits(factExtractionBatch: 4), for: handle)
        _ = try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: t0)
        #if MOOTX01_DEVELOPER
        await kit.configureSignalLog(NSTemporaryDirectory() + UUID().uuidString, for: handle)
        #endif

        let residentBefore = await kit.residentRegistries(for: handle)
        // The four cleared on close, plus the three `open` populates, plus
        // the two more cleared on close.
        for expected in ["subjectProducers", "schedulers", "graphCaches",
                         "preferenceStores", "registry", "storages", "mountStates",
                         "dutyLimitsByHandle", "dutyQueued", "pendingRetrainReasons"] {
            let message = """
                precondition: \(expected) must hold an entry before close — \
                resident: \(residentBefore)
                """
            #expect(residentBefore.contains(expected), Comment(rawValue: message))
        }

        #if MOOTX01_DEVELOPER
        #expect(residentBefore.contains("signalLogByHandle"))
        #endif

        try await kit.close(handle)

        let residentAfter = await kit.residentRegistries(for: handle)
        let leakMessage = """
            close left \(residentAfter.count) per-estate registries holding an entry \
            for the handle: \(residentAfter).
            Handles are equal across reopens, so anything left here resolves on the \
            NEXT open of this estate as state the caller never registered. Clear it \
            in BOTH paths of close(_:) in GeniusLocusKit+close.swift (the one where \
            the estate flush throws and the one where it succeeds), teardown-ordered \
            if the value owns a worker, a lease, or a connection.
            """
        #expect(residentAfter.isEmpty, Comment(rawValue: leakMessage))
    }
}
