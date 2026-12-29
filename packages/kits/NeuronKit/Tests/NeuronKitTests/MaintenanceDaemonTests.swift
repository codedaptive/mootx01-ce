// MaintenanceDaemonTests.swift
//
// Conformance tests for the maintenance daemon (NEURONKIT_SPEC § 4 I-3,
// § 5 B-4a, § 9 C-4).
// Covers (peer-file mirror): Maintenance/MaintenanceDaemon.swift,
// Maintenance/MaintenanceDecision.swift,
// Maintenance/MaintenancePolicy.swift, Maintenance/MaintenanceSeams.swift
// — the decision core, policy, and seams are exercised through the
// daemon over the shared seam fakes below. Covers C-3 (all three scan
// categories detected and proposed), C-4 / C-12 (content-tampered entry
// rejected at ingress; the rejection is COUNTED and the daemon alerts via
// an integrity proposal keyed on the rejected count; clean chain with zero
// rejections → no integrity proposal), C-6 (exactly one diary entry per
// cycle), B-2 (every detected issue is a proposal, never an action), B-4
// (idempotency across cycles), the policy-store round-trip, the pump tick
// cadence, and the QID-pending enrichment retry batch (success path flips
// provenance bits, failure path stays pending, counters move, B-10a zero
// trace-rows).
//
// All substrate interaction is through NeuronKit-owned seams; these
// tests inject in-memory fakes, including anchor lookup (no FDC build).
// They import GeniusLocusKit and LocusKit
// only for the value types (ProposeFrame, Drawer, DiaryEntry,
// UnifiedAuditLog) — never for a write path (B-1). The clock is injected
// by passing `now` into every cycle/pump; there are no wall-clock sleeps.
// The audit-break tests exercise the REAL `UnifiedAuditLog` ingress and
// the REAL `AuditChainVerifier`. `UnifiedAuditLog` rejects content-hash-
// mismatched entries at the add / init(entries:) ingress boundary, so a
// tampered entry never reaches the verifier's walk and the chain itself
// always reports vacuously valid. The daemon therefore alerts on the log's
// real `rejectedEntryCount` (incremented by the real `add()` on every
// rejected entry), which rides along in the
// `MaintenanceSubstrateReader.currentAuditLog()` snapshot;
// `MaintenanceDecision.decide` step 0 alerts on that count independently of
// `valid`. This keeps C-4/C-12 alerting at the ingress boundary rather than
// the chain-walk boundary.
//
// Every cycle/pump test holds the shared Intellectus lock: QID and node-invariant
// counters report even with empty inputs. The policy-only round-trip does not
// run a cycle or emit, so it remains lock-free.

import Testing
import Foundation
import EideticLib
import SubstrateTypes
import GeniusLocusKit
@testable import NeuronKit

// MARK: - In-memory seam fakes

/// Records every write the daemon makes. The presence of exactly three
/// methods — and the absence of any broader remediation method — is
/// itself the structural proof of the never-remediate invariant (B-2).
/// The QID update is recorded so the QID retry tests can assert
/// that the provenance bitmap was written with the correct new value.
actor RecordingSink: MaintenanceProposalSink {
    private(set) var proposals: [ProposeFrame] = []
    private(set) var diaryEntries: [DiaryEntry] = []
    /// The `now` each `recordCycleDiary` call received, in call order.
    private(set) var diaryInstants: [Date] = []
    /// (rowID, newProvenance) pairs from QID-pending retry writes.
    private(set) var enrichmentUpdates: [(rowID: RowID, newProvenance: Int64)] = []

    func propose(_ frame: ProposeFrame, now: Date) async throws { proposals.append(frame) }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {
        diaryEntries.append(entry)
        diaryInstants.append(now)
    }
    func updateEnrichmentStatus(rowID: RowID, newProvenance: Int64, now: Date) async throws {
        enrichmentUpdates.append((rowID: rowID, newProvenance: newProvenance))
    }

    func proposalCount() -> Int { proposals.count }
    func proposalKindCount(_ kind: ProposalKind) -> Int {
        proposals.filter { $0.kind == kind }.count
    }
    func diaryCount() -> Int { diaryEntries.count }
    func enrichmentUpdateCount() -> Int { enrichmentUpdates.count }
    func enrichmentUpdate(for rowID: RowID) -> Int64? {
        enrichmentUpdates.first(where: { $0.rowID == rowID })?.newProvenance
    }
}

/// Records whether the daily timing-derivation health duty was invoked and
/// what watermark it received. Returns a configurable new watermark so callers
/// can assert that the daemon persisted the advanced value.
private actor FakeHealthDuty: PerformanceHealthDuty {
    private(set) var callCount: Int = 0
    private(set) var receivedWatermarkMs: Int64 = 0
    /// The watermark value this fake returns to the daemon on each call.
    let returnWatermarkMs: Int64

    init(returnWatermarkMs: Int64 = 1_000_000) {
        self.returnWatermarkMs = returnWatermarkMs
    }

    func runHealthDuty(watermarkMs: Int64, now: Date) async throws -> Int64 {
        callCount += 1
        receivedWatermarkMs = watermarkMs
        return returnWatermarkMs
    }
}

/// A duty seam that always throws. Used to verify that duty failures
/// are caught and swallowed inside `runCycle` — the diary entry and
/// the cycle report must still be produced.
private actor FakeFailingHealthDuty: PerformanceHealthDuty {
    private(set) var callCount: Int = 0
    struct DutyError: Error {}

    func runHealthDuty(watermarkMs: Int64, now: Date) async throws -> Int64 {
        callCount += 1
        throw DutyError()
    }
}

/// A sink that throws on the Nth `propose` (0-based), recording every frame
/// whose write succeeded. Used to prove B-4 idempotency: a key must not be
/// committed to `proposedKeys` unless ITS proposal was persisted, so a
/// transient write failure cannot permanently suppress a finding.
struct SinkError: Error {}
private actor FailingSink: MaintenanceProposalSink {
    private(set) var proposals: [ProposeFrame] = []
    private(set) var diaryEntries: [DiaryEntry] = []
    private let failAt: Int
    private var proposeCalls = 0

    init(failAt: Int) { self.failAt = failAt }

    func propose(_ frame: ProposeFrame, now: Date) async throws {
        defer { proposeCalls += 1 }
        if proposeCalls == failAt { throw SinkError() }
        proposals.append(frame)
    }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws { diaryEntries.append(entry) }
    func updateEnrichmentStatus(rowID: RowID, newProvenance: Int64, now: Date) async throws {}

    func proposalCount() -> Int { proposals.count }
    func proposedTargets() -> Set<String> { Set(proposals.map(\.target)) }
}

/// Returns whatever substrate state the test configures.
///
/// The `qidPending` array is the seam's view of drawers with
/// enrichment-status `qid_pending`. Tests seed this independently of
/// `active` so the two scans (decay vs QID-retry) are exercised
/// in isolation. B-10a: `qidPendingDrawers` is an internal maintenance
/// read — the fake returns it without writing any trace rows.
actor FakeMaintenanceReader: MaintenanceSubstrateReader {
    var active: [Drawer]
    var allActive: [Drawer]?
    var tombstoned: [Drawer]
    var references: [LearnedReferenceObservation]
    var auditLog: UnifiedAuditLog
    /// Drawers returned from `qidPendingDrawers(limit:)`, set by the QID retry tests.
    var qidPending: [Drawer]

    init(
        active: [Drawer] = [],
        allActive: [Drawer]? = nil,
        tombstoned: [Drawer] = [],
        references: [LearnedReferenceObservation] = [],
        auditLog: UnifiedAuditLog = UnifiedAuditLog(),
        qidPending: [Drawer] = []
    ) {
        self.active = active
        self.allActive = allActive
        self.tombstoned = tombstoned
        self.references = references
        self.auditLog = auditLog
        self.qidPending = qidPending
    }

    func activeDrawers() async throws -> [Drawer] { active }
    func allActiveDrawers() async throws -> [Drawer] { allActive ?? active }
    func tombstonedDrawers() async throws -> [Drawer] { tombstoned }
    func learnedReferences() async throws -> [LearnedReferenceObservation] { references }
    func currentAuditLog() async throws -> UnifiedAuditLog { auditLog }
    func qidPendingDrawers(limit: Int) async throws -> [Drawer] {
        // Honour the cap: the daemon controls the limit, but the seam must
        // respect it. Returns up to `limit` rows from the seeded list.
        Array(qidPending.prefix(limit))
    }
}

// MARK: - Builders

let maintenanceT0 = Date(timeIntervalSince1970: 1_800_000_000)
private let fixedRowUUID = UUID(uuidString: "00000000-0000-0000-0000-000000000001")!

/// A drawer with the adjective axes set via the bitmap (no Bool stored
/// property). Sensitivity sits in bits 6–11, exportability in bits 12–17
/// (cookbook §2.3, both 6-bit fields). Raw values are already at the
/// correct magnitude for the 6-bit field, so the shift IS the field's
/// bit offset — no additional scaling.
private func drawer(
    id: String,
    filedAt: Date,
    sensitivity: AdjectiveSensitivity = .normal,
    exportability: AdjectiveExportability = .private_,
    tombstonedAt: Date? = nil,
    stateRaw: Int64 = 0
) -> Drawer {
    // State is adjective bits 0-5 (cookbook §2.3); raw 0 is active.
    let bitmap = Int64(sensitivity.rawValue << 6) | Int64(exportability.rawValue << 12) | stateRaw
    return Drawer(
        id: id,
        content: "content",
        parentNodeId: "test-room-node",
        addedBy: "test",
        filedAt: filedAt,
        embeddingModelID: "",
        tombstonedAt: tombstonedAt,
        adjectiveBitmap: bitmap
    )
}

/// A clean audit log: one entry minted through the computing
/// initializer, so its stored id matches its recomputed content hash.
func cleanAuditLog() -> UnifiedAuditLog {
    let e = UnifiedAuditEntry(
        tier: .locus,
        hlc: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1),
        verb: .capture,
        rowID: fixedRowUUID,
        fieldPath: "content",
        beforeValue: .null,
        afterValue: .string("x")
    )
    return UnifiedAuditLog(entries: [e])
}

/// A tampered audit log: one entry built through the explicit-id
/// initializer with an all-zero id, so its stored id does not match the
/// SHA-256 of its wire encoding. `UnifiedAuditLog.init(entries:)` routes
/// every entry through `add`, which recomputes the content id and
/// rejects the entry when it does not match, so the returned log is empty.
/// This fixture therefore exercises the ingress defence, not the chain
/// verifier: the tampered entry never reaches `AuditChainVerifier`.
private func tamperedAuditLog() -> UnifiedAuditLog {
    let zeroID = [UInt8](repeating: 0, count: 32)
    let e = UnifiedAuditEntry(
        id: zeroID,
        tier: .locus,
        hlc: HLC(physicalTime: 2_000, logicalCount: 0, nodeID: 1),
        verb: .mutate,
        rowID: fixedRowUUID,
        fieldPath: "content",
        beforeValue: .string("a"),
        afterValue: .string("b")
    )
    return UnifiedAuditLog(entries: [e])
}

// The default lookup models empty content; tests needing resolved content
// override it without loading the FDC artifacts.
private func daemon(
    reader: FakeMaintenanceReader,
    sink: RecordingSink,
    policyStore: MaintenancePolicyStore = InMemoryMaintenancePolicyStore(),
    performanceHealthDuty: (any PerformanceHealthDuty)? = nil,
    anchorLookup: @escaping @Sendable (String) -> Anchor = { _ in
        Anchor(code: "", wikidataQID: nil, confidence: 0, dataVersion: "test")
    }
) -> MaintenanceDaemon {
    MaintenanceDaemon(
        reader: reader,
        sink: sink,
        policyStore: policyStore,
        performanceHealthDuty: performanceHealthDuty,
        anchorLookup: anchorLookup
    )
}

@Suite("Maintenance daemon conformance")
struct MaintenanceDaemonTests {

    // MARK: - C-3: all three scan categories detected and proposed

    @Test("C-3: all three scan categories emit a proposal")
    func c3AllThreeScanCategoriesEmitAProposal() async throws {
        try await withSharedIntellectusLock {
            // One row per scan category, so each row hits exactly one category.
            let decayed = drawer(
                id: "d-decay", filedAt: maintenanceT0.addingTimeInterval(-40 * 86_400)
            )
            let tomb = drawer(
                id: "d-tomb", filedAt: maintenanceT0.addingTimeInterval(-100 * 86_400),
                tombstonedAt: maintenanceT0.addingTimeInterval(-10 * 86_400)
            )
            let reader = FakeMaintenanceReader(
                active: [decayed],
                tombstoned: [tomb],
                references: [LearnedReferenceObservation(referenceRowID: "ref-1", sourceDriftFraction: 0.5)],
                auditLog: cleanAuditLog()
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            #expect(report.decayCandidates == 1)
            #expect(report.tombstoneCandidates == 1)
            #expect(report.byReferenceDrifts == 1)
            #expect(report.proposalsEmitted.count == 3, "one proposal per scan category")

            // The clean audit log produced no integrity proposal.
            #expect(report.auditChecked == true)
            #expect(report.auditReport?.valid == true)

            // Each category's kind is present in the emission.
            let kinds = report.proposalsEmitted.map(\.kind)
            #expect(kinds.filter { $0 == .mutateCandidate }.count == 2, "decay + tombstone both mutate-candidate")
            #expect(kinds.contains(.byReferenceDrift))
        }
    }

    // MARK: - Accepted rows are left out of the decay scan

    @Test("an accepted drawer past the decay window is untouched by the decay scan; an active one beside it is still a candidate")
    func acceptedDrawerIsLeftOutOfTheDecayScan() async throws {
        try await withSharedIntellectusLock {
            let old = maintenanceT0.addingTimeInterval(-40 * 86_400)
            // Accepted is state raw 3 (cookbook §2.3).
            let accepted = drawer(id: "d-accepted", filedAt: old, stateRaw: 3)
            #expect(accepted.state == .accepted)
            let active = drawer(id: "d-active", filedAt: old)
            let sink = RecordingSink()
            let d = daemon(reader: FakeMaintenanceReader(active: [accepted, active], auditLog: cleanAuditLog()), sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0, categories: .decay)

            #expect(report.decayCandidates == 1, "only the active drawer is a decay candidate")
            #expect(report.proposalsEmitted.count == 1)
            #expect(!report.proposalsEmitted.contains { $0.target == "d-accepted" }, "no proposal names the accepted drawer")
            #expect(report.proposalsEmitted.contains { $0.target == "d-active" })
        }
    }

    // MARK: - C-4 / C-12: content-tampered entry is rejected at ingress; the rejection is alerted

    @Test("C-4/C-12: content-tampered entry is rejected at ingress; the walked chain is vacuously valid but the daemon still alerts on the rejection")
    func c4TamperedEntryRejectedAtIngressDaemonAlertsOnRejection() async throws {
        try await withSharedIntellectusLock {
            // Pin the ingress defence first: the tampered fixture yields an empty
            // log before it reaches the daemon, and the real `add()` that rejected
            // it incremented the real `rejectedEntryCount`.
            let tampered = tamperedAuditLog()
            #expect(tampered.count == 0, "content-hash-mismatched entry rejected at add / init(entries:) boundary")
            #expect(tampered.rejectedEntryCount == 1, "the real ingress path counts the rejection (AUDIT-ALERT-RESTORE)")

            let reader = FakeMaintenanceReader(auditLog: tampered)
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            #expect(report.auditChecked == true)
            #expect(report.auditReport?.valid == true, "the walked chain is vacuously valid — the tampered entry never reached it")
            #expect(report.auditReport?.entryCount == 0)
            // Even though the chain walk is clean, the ingress-rejection count
            // surfaces as exactly one integrity proposal (C-4/C-12 at ingress).
            #expect(report.proposalsEmitted.count == 1, "the ingress rejection is alerted via exactly one integrity proposal")
            let proposal = try #require(report.proposalsEmitted.first)
            #expect(proposal.kind == .other("audit_integrity"))
            #expect(proposal.target == "audit-rejected-1")
            #expect(proposal.justification?.contains("1") == true, "the proposal names the rejected count")
        }
    }

    @Test("C-4/C-12: a second cycle over the same rejected-count snapshot suppresses the duplicate (B-4)")
    func c4SameRejectedCountAcrossCyclesSuppressesDuplicate() async throws {
        try await withSharedIntellectusLock {
            // The seam is a snapshot fixture, so both cycles see the identical
            // already-rejected log (rejectedEntryCount == 1 both times) — this
            // is the steady-state "known, unresolved corruption" case, which
            // B-4 correctly suppresses after the first alert rather than
            // re-proposing every cycle.
            let tampered = tamperedAuditLog()
            let reader = FakeMaintenanceReader(auditLog: tampered)
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let first = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            #expect(first.proposalsEmitted.count == 1)

            let second = try await d.triggerMaintenanceCycle(now: maintenanceT0.addingTimeInterval(600))
            #expect(second.proposalsEmitted.count == 0, "identical rejected count already alerted — suppressed as a B-4 duplicate")
            #expect(second.suppressedDuplicates == 1)
        }
    }

    @Test("C-4: clean audit log emits no integrity proposal")
    func c4CleanAuditLogEmitsNoIntegrityProposal() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog())
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            #expect(report.auditChecked == true)
            #expect(report.auditReport?.valid == true)
            #expect(report.proposalsEmitted.count == 0, "clean chain proposes nothing")
        }
    }

    // MARK: - C-6: exactly one diary entry per cycle

    @Test("C-6: one diary entry per cycle filed under the maintenance wing")
    func c6OneDiaryEntryPerCycleFiledUnderMaintenanceWing() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog())
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            let afterOne = await sink.diaryCount()
            #expect(afterOne == 1)
            #expect(report.diaryEntry.wing == "wing_maintenance-daemon")
            #expect(report.diaryEntry.agentName == "maintenance-daemon")
            // The sink is handed the cycle's now, which is also the entry's filedAt.
            #expect(await sink.diaryInstants == [Date(timeIntervalSince1970: 1_800_000_000)])
            #expect(report.diaryEntry.filedAt == Date(timeIntervalSince1970: 1_800_000_000))

            _ = try await d.triggerMaintenanceCycle(now: maintenanceT0.addingTimeInterval(600))
            _ = try await d.triggerMaintenanceCycle(now: maintenanceT0.addingTimeInterval(1_200))
            let afterThree = await sink.diaryCount()
            #expect(afterThree == 3, "every cycle writes exactly one DiaryEntry")
        }
    }

    // MARK: - B-2: every detected issue is a proposal, never an action

    @Test("B-2: every detected issue is a proposal, never an action")
    func b2EveryDetectedIssueIsAProposalNeverAnAction() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeMaintenanceReader(
                active: [drawer(id: "d-decay", filedAt: maintenanceT0.addingTimeInterval(-40 * 86_400))],
                auditLog: cleanAuditLog()
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            // The detected decay candidate produced a proposal — and the sink
            // exposes only propose + recordCycleDiary, so the daemon
            // structurally cannot remediate. The only writes this cycle were
            // one proposal and one diary entry.
            #expect(report.decayCandidates == 1)
            #expect(report.proposalsEmitted.count == 1)
            let total = await sink.proposalCount()
            #expect(total == 1)
            let diary = await sink.diaryCount()
            #expect(diary == 1)
        }
    }

    // MARK: - B-4: idempotency across cycles

    @Test("B-4: second cycle over unchanged state proposes nothing new")
    func b4SecondCycleOverUnchangedStateProposesNothingNew() async throws {
        try await withSharedIntellectusLock {
            let decayed = drawer(id: "d-decay", filedAt: maintenanceT0.addingTimeInterval(-40 * 86_400))
            let tomb = drawer(
                id: "d-tomb", filedAt: maintenanceT0.addingTimeInterval(-100 * 86_400),
                tombstonedAt: maintenanceT0.addingTimeInterval(-10 * 86_400)
            )
            let reader = FakeMaintenanceReader(
                active: [decayed],
                tombstoned: [tomb],
                references: [LearnedReferenceObservation(referenceRowID: "ref-1", sourceDriftFraction: 0.5)],
                auditLog: cleanAuditLog()
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let first = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            #expect(first.proposalsEmitted.count == 3)

            // Second cycle over identical state: every candidate is still
            // detected, but every key was already proposed, so nothing new
            // is emitted and all three are counted as suppressed duplicates.
            let second = try await d.triggerMaintenanceCycle(now: maintenanceT0.addingTimeInterval(60))
            #expect(second.proposalsEmitted.count == 0, "already-proposed candidates are suppressed")
            #expect(second.suppressedDuplicates == 3)

            let total = await sink.proposalCount()
            #expect(total == 3)
        }
    }

    // MARK: - B-4: a failed proposal write must not suppress the finding

    @Test("B-4: a sink failure mid-cycle does not permanently suppress unwritten findings")
    func b4FailedProposalIsRetriedNextCycle() async throws {
        try await withSharedIntellectusLock {
            // Three detected candidates → three proposals in scan order. The sink
            // throws on the 3rd propose (index 2), so decisions 0 and 1 persist
            // and decision 2 fails. A key enters proposedKeys only after ITS
            // propose succeeds, so only 0 and 1 are remembered and finding 2 is
            // re-emitted next cycle rather than permanently silenced.
            let decayed = drawer(id: "d-decay", filedAt: maintenanceT0.addingTimeInterval(-40 * 86_400))
            let tomb = drawer(
                id: "d-tomb", filedAt: maintenanceT0.addingTimeInterval(-100 * 86_400),
                tombstonedAt: maintenanceT0.addingTimeInterval(-10 * 86_400))
            func freshReader() -> FakeMaintenanceReader {
                FakeMaintenanceReader(
                    active: [decayed],
                    tombstoned: [tomb],
                    references: [LearnedReferenceObservation(referenceRowID: "ref-1", sourceDriftFraction: 0.5)],
                    auditLog: cleanAuditLog())
            }

            // Cycle 1: sink throws at propose index 2 → the cycle throws.
            let failingSink = FailingSink(failAt: 2)
            let policyStore = InMemoryMaintenancePolicyStore()
            let d = MaintenanceDaemon(reader: freshReader(), sink: failingSink, policyStore: policyStore)
            await #expect(throws: SinkError.self) {
                _ = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            }
            // Exactly two proposals were written before the throw.
            let firstWritten = await failingSink.proposedTargets()
            #expect(firstWritten.count == 2, "only the two pre-failure proposals persisted")

            // Cycle 2: the failing sink no longer fails (its failAt index is past),
            // same daemon (retains proposedKeys). The two committed findings are
            // suppressed as duplicates; the one whose write never landed is
            // re-emitted — NOT permanently suppressed.
            let second = try await d.triggerMaintenanceCycle(now: maintenanceT0.addingTimeInterval(60))
            #expect(second.proposalsEmitted.count == 1,
                    "the unwritten finding is retried, not suppressed")
            #expect(second.suppressedDuplicates == 2,
                    "only the two successfully-written findings are treated as already-proposed")

            let allWritten = await failingSink.proposedTargets()
            #expect(allWritten.count == 3, "all three findings reach the sink across the retry")
        }
    }

    // MARK: - Policy round-trips through the manifest seam

    @Test("policy round-trips through the manifest seam")
    func policyRoundTripsThroughManifestSeam() async throws {
        let store = InMemoryMaintenancePolicyStore()
        let reader = FakeMaintenanceReader()
        let sink = RecordingSink()
        let d = daemon(reader: reader, sink: sink, policyStore: store)

        try await d.registerMaintenancePolicy(
            tickIntervalMs: 120_000,
            auditCheckIntervalMs: 60_000,
            decayWindowSeconds: 1_000,
            tombstoneGraceSeconds: 500,
            byReferenceDriftThreshold: 0.6
        )

        // A fresh daemon over the same store loads the persisted policy.
        let d2 = daemon(reader: reader, sink: sink, policyStore: store)
        try await d2.loadPersistedPolicy()
        let loaded = await d2.currentPolicy()
        #expect(loaded == MaintenancePolicy(
            tickIntervalMs: 120_000,
            auditCheckIntervalMs: 60_000,
            decayWindowSeconds: 1_000,
            tombstoneGraceSeconds: 500,
            byReferenceDriftThreshold: 0.6
        ))
    }

    // MARK: - QID-pending enrichment retry batch

    // ── B-10a: internal maintenance reads must not write recall-trace rows.
    // The FakeMaintenanceReader implementation satisfies this structurally: it returns
    // qid-pending drawers from the in-memory list without touching any trace
    // store. The daemon never sets trace_limit on the read path; zero trace
    // rows is guaranteed by the seam design.

    @Test("Board-14: zero pending drawers — all QID counters are zero")
    func board14ZeroPendingDrawersAllCountersZero() async throws {
        try await withSharedIntellectusLock {
            // Seed no qid-pending drawers. The retry batch should find nothing
            // and emit all-zero counters.
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: [])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            #expect(report.qidRetried == 0)
            #expect(report.qidResolved == 0)
            #expect(report.qidStillPending == 0)
            let updates = await sink.enrichmentUpdateCount()
            #expect(updates == 0, "no enrichment writes when there are no pending drawers")
        }
    }

    @Test("Q-ID completion: unresolved drawers reach the qidProposed terminal — proposal filed, status flipped")
    func board14UnresolvedReachesQidProposedTerminal() async throws {
        try await withSharedIntellectusLock {
            // The fake lookup returns an empty-code Anchor with no QID for
            // these empty drawers. An unresolved retry must not leave durable
            // qid_pending state: the daemon must file an enrichment proposal and
            // flip the status to the terminal in-workflow state qidProposed (4).
            //
            // The enrichment-status field in the seeded provenance is qid_pending
            // (bits 36-41 == 1); after the cycle it must be qid_proposed (4).
            let qidPendingBit: Int64 = 1 << 36
            let qidProposedBit: Int64 = 4 << 36
            let pendingA = Drawer(
                id: "qid-pending-a",
                content: "",
                parentNodeId: "test-room-node",
                addedBy: "test",
                filedAt: maintenanceT0,
                embeddingModelID: "",
                tombstonedAt: nil,
                provenance: qidPendingBit,
                adjectiveBitmap: 0
            )
            let pendingB = Drawer(
                id: "qid-pending-b",
                content: "",
                parentNodeId: "test-room-node",
                addedBy: "test",
                filedAt: maintenanceT0,
                embeddingModelID: "",
                tombstonedAt: nil,
                provenance: qidPendingBit,
                adjectiveBitmap: 0
            )
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: [pendingA, pendingB])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            #expect(report.qidRetried == 2)
            // None resolved (empty content → no QID).
            #expect(report.qidResolved == 0)
            // Both reached the terminal in-workflow state. NONE durable-pending.
            #expect(report.qidProposed == 2)
            #expect(report.qidStillPending == 0)
            // One enrichment proposal AND one status write per unresolved drawer.
            let enrichmentProposals = await sink.proposalKindCount(.enrichment)
            #expect(enrichmentProposals == 2)
            let updates = await sink.enrichmentUpdateCount()
            #expect(updates == 2)
            // Each status write flipped bits 36-41 to qidProposed (4).
            let writtenA = await sink.enrichmentUpdate(for: "qid-pending-a")
            let writtenB = await sink.enrichmentUpdate(for: "qid-pending-b")
            #expect(((writtenA ?? 0) & (0x3F << 36)) == qidProposedBit)
            #expect(((writtenB ?? 0) & (0x3F << 36)) == qidProposedBit)
            #expect(report.qidRetried == report.qidResolved + report.qidProposed + report.qidStillPending)
        }
    }

    @Test("Q-ID completion: counter integrity holds — retried == resolved + proposed + still-pending; none durable-pending")
    func board14CounterIntegrityHoldsAcrossOutcomes() async throws {
        try await withSharedIntellectusLock {
            // Script one resolved drawer and two unresolved drawers. The
            // structural invariant across both outcomes is that
            // `qidRetried == qidResolved + qidProposed + qidStillPending` and that
            // qidStillPending is 0 (no real write failures in the fake sink), so
            // every drawer reaches a terminal. The enrichment-update count equals
            // resolved + proposed (both flip the status field).
            let drawers = (0..<3).map { i in
                Drawer(
                    id: "qid-drawer-\(i)",
                    content: "drawer content \(i)",
                    parentNodeId: "test-room-node",
                    addedBy: "test",
                    filedAt: maintenanceT0,
                    embeddingModelID: "",
                    tombstonedAt: nil,
                    provenance: 1 << 36,
                    adjectiveBitmap: 0
                )
            }
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: drawers)
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink, anchorLookup: { content in
                if content == "drawer content 0" {
                    return Anchor(code: "510", wikidataQID: "Q395", confidence: 32, dataVersion: "test")
                }
                return Anchor(code: "000", wikidataQID: nil, confidence: 32, dataVersion: "test")
            })

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            // Counter integrity: retried == resolved + proposed + still-pending.
            #expect(report.qidRetried == 3)
            #expect(report.qidRetried == report.qidResolved + report.qidProposed + report.qidStillPending)
            // The gate: no drawer left durable-pending.
            #expect(report.qidStillPending == 0)

            // One enrichment-status write per resolved drawer AND per proposed
            // drawer (both flip the status field).
            let updates = await sink.enrichmentUpdateCount()
            #expect(updates == report.qidResolved + report.qidProposed)
        }
    }

    @Test("Board-14: success path — resolved drawer gets provenance bits flipped to qidCompleted")
    func board14SuccessPathProvenanceBitsFlippedToQidCompleted() async throws {
        try await withSharedIntellectusLock {
            // Seed a drawer whose provenance has enrichment-status bits (36-41)
            // set to qid_pending (value 1). The fake lookup returns a QID, so
            // the daemon must flip those bits to qid_completed (value 2) while
            // preserving all other provenance bits.
            //
            // The provenance computation: the input provenance has bits 36-41 == 1
            // (qid_pending). After a successful retry:
            //   newProvenance = (provenance & ~(0x3F << 36)) | (2 << 36)
            //
            // Provenance value with only qid_pending set:
            //   qidPendingProvenance = 1 << 36 = 68_719_476_736
            // Expected after resolution:
            //   qidCompletedProvenance = 2 << 36 = 137_438_953_472
            let qidPendingBit: Int64 = 1 << 36
            let qidCompletedBit: Int64 = 2 << 36

            let pendingDrawer = Drawer(
                id: "qid-resolve-test",
                content: "mathematics",
                parentNodeId: "test-room-node",
                addedBy: "test",
                filedAt: maintenanceT0,
                embeddingModelID: "",
                tombstonedAt: nil,
                provenance: qidPendingBit,
                adjectiveBitmap: 0
            )
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: [pendingDrawer])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink, anchorLookup: { _ in
                Anchor(code: "510", wikidataQID: "Q395", confidence: 32, dataVersion: "test")
            })

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            #expect(report.qidRetried == 1)
            // Counter invariant always holds; never durable-pending.
            #expect(report.qidRetried == report.qidResolved + report.qidProposed + report.qidStillPending)
            #expect(report.qidStillPending == 0)

            #expect(report.qidResolved == 1)
            let updates = await sink.enrichmentUpdateCount()
            #expect(updates == 1)
            let written = await sink.enrichmentUpdate(for: "qid-resolve-test")
            let writtenBits = (written ?? 0) & (0x3F << 36)
            #expect(writtenBits == qidCompletedBit,
                    "enrichment-status bits must be flipped to qidCompleted (2 << 36)")
        }
    }

    @Test("Board-14: bounded scan cap is honoured — limit respected by seam")
    func board14BoundedScanCapHonoured() async throws {
        try await withSharedIntellectusLock {
            // Seed 100 pending drawers. The retry batch cap is 64. The FakeMaintenanceReader
            // respects the `limit` parameter and returns at most 64 drawers;
            // the daemon's qidRetried counter must be ≤ 64.
            let manyPending = (0..<100).map { i in
                Drawer(
                    id: "qid-cap-test-\(i)",
                    content: "",
                    parentNodeId: "test-room-node",
                    addedBy: "test",
                    filedAt: maintenanceT0,
                    embeddingModelID: "",
                    tombstonedAt: nil,
                    adjectiveBitmap: 0
                )
            }
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: manyPending)
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            // The daemon passes GLK's `QID_RETRY_SCAN_CAP` (64) to the seam as the limit.
            // The seam returns at most 64 rows. So qidRetried must be exactly 64.
            #expect(report.qidRetried == 64,
                    "bounded scan must honour the 64-row cap; got \(report.qidRetried)")
            #expect(report.qidRetried == report.qidResolved + report.qidProposed + report.qidStillPending)
            // Every processed row reached a terminal — none durable-pending.
            #expect(report.qidStillPending == 0)
            #expect(report.qidProposed == 64)
        }
    }

    @Test("Board-14: diary entry includes QID retry telemetry summary")
    func board14DiaryEntryIncludesQidTelemetrySummary() async throws {
        try await withSharedIntellectusLock {
            // The cycle diary entry must include the qid-retried, qid-resolved,
            // and qid-pending counts in its text. This is observable state:
            // operators reading the diary can see retry progress.
            let pendingDrawer = Drawer(
                id: "qid-diary-test",
                content: "",
                parentNodeId: "test-room-node",
                addedBy: "test",
                filedAt: maintenanceT0,
                embeddingModelID: "",
                tombstonedAt: nil,
                adjectiveBitmap: 0
            )
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: [pendingDrawer])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            // The diary entry text must reference all four QID telemetry fields.
            let text = report.diaryEntry.entry
            #expect(text.contains("qid-retried"), "diary must include qid-retried count")
            #expect(text.contains("qid-resolved"), "diary must include qid-resolved count")
            #expect(text.contains("qid-proposed"), "diary must include qid-proposed count")
            #expect(text.contains("qid-pending"), "diary must include qid-pending count")
        }
    }

    // MARK: - pump tick cadence (injectable clock, no wall-clock sleeps)

    @Test("pump fires on the configured tick interval only")
    func pumpFiresOnConfiguredTickIntervalOnly() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeMaintenanceReader(auditLog: cleanAuditLog())
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)
            try await d.registerMaintenancePolicy(tickIntervalMs: 300_000)

            // First pump always fires (no prior tick).
            let first = try await d.pump(now: maintenanceT0)
            #expect(first != nil)

            // Before the interval elapses: not due.
            let early = try await d.pump(now: maintenanceT0.addingTimeInterval(100))
            #expect(early == nil, "tick must not fire before the 300s interval elapses")

            // At the interval: fires.
            let second = try await d.pump(now: maintenanceT0.addingTimeInterval(300))
            #expect(second != nil, "tick fires once the interval has elapsed")
        }
    }

    // MARK: - node-tree invariant verification

    @Test("node invariant: consistent drawers produce zero violations")
    func nodeInvariantConsistentDrawersZeroViolations() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeMaintenanceReader(active: [
                drawer(id: "d-1", filedAt: maintenanceT0),
                drawer(id: "d-2", filedAt: maintenanceT0),
            ])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)
            try await d.registerMaintenancePolicy(decayWindowSeconds: 999_999)
            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            #expect(report.nodeInvariantViolations == 0)
            #expect(report.diaryEntry.entry.contains("node-invariant-violations 0"))
        }
    }

    @Test("node invariant: empty parentNodeId triggers I-NT-3 violation")
    func nodeInvariantEmptyParentNodeId() async throws {
        try await withSharedIntellectusLock {
            let orphan = Drawer(
                id: "d-orphan",
                content: "orphan",
                parentNodeId: "",
                addedBy: "test",
                filedAt: maintenanceT0,
                embeddingModelID: "",
                tombstonedAt: nil,
                adjectiveBitmap: 0
            )
            let reader = FakeMaintenanceReader(active: [
                drawer(id: "d-ok", filedAt: maintenanceT0),
                orphan,
            ])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)
            try await d.registerMaintenancePolicy(decayWindowSeconds: 999_999)
            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            #expect(report.nodeInvariantViolations >= 1)
        }
    }

    // MARK: - performance-health duty

    /// Duty fires on the first cycle (lastPerformanceHealthAt = nil → always due).
    /// After the cycle the fake records one call and received the initial watermark (0).
    /// The duty's return value (1_000_000) becomes the daemon's stored watermark
    /// and is passed to the next due call.
    @Test("A7: health duty fires on first cycle (lastPerformanceHealthAt nil → due)")
    func a7HealthDutyFiresOnFirstCycle() async throws {
        try await withSharedIntellectusLock {
            let duty = FakeHealthDuty(returnWatermarkMs: 1_000_000)
            let reader = FakeMaintenanceReader()
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink, performanceHealthDuty: duty)
            try await d.registerMaintenancePolicy(decayWindowSeconds: 999_999)

            _ = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            let calls = await duty.callCount
            let receivedWatermark = await duty.receivedWatermarkMs
            #expect(calls == 1, "duty must fire exactly once on the first cycle")
            // Initial watermark is 0 (no prior run, start from beginning of log).
            #expect(receivedWatermark == 0, "first call must pass watermark 0 (start of log)")

            // Diary entry was still written (duty fires inside the cycle, not after).
            let diaryCount = await sink.diaryCount()
            #expect(diaryCount == 1, "diary entry must be written even when duty runs")
        }
    }

    /// Within 24 h, the duty must NOT re-fire. After a first cycle at maintenanceT0
    /// (which sets lastPerformanceHealthAt = maintenanceT0), a second cycle at maintenanceT0 + 12 h
    /// is within the 24 h gate and must not call the duty again.
    @Test("A7: health duty is skipped when < 24 h have elapsed")
    func a7HealthDutySkippedWhenNotDue() async throws {
        try await withSharedIntellectusLock {
            let duty = FakeHealthDuty(returnWatermarkMs: 1_000_000)
            let reader = FakeMaintenanceReader()
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink, performanceHealthDuty: duty)
            try await d.registerMaintenancePolicy(decayWindowSeconds: 999_999)

            // First cycle: fires the duty and sets lastPerformanceHealthAt = maintenanceT0.
            _ = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            // Second cycle: 12 h later — still within the 24 h cadence.
            let twelveHoursLater = maintenanceT0.addingTimeInterval(12 * 3_600)
            _ = try await d.triggerMaintenanceCycle(now: twelveHoursLater)

            let calls = await duty.callCount
            #expect(calls == 1, "duty must not fire when < 24 h have elapsed since last run")
        }
    }

    /// When the duty throws, the cycle must complete normally: the diary entry
    /// is still written, the cycle report is returned, and no error propagates
    /// to the caller. The failure posture is best-effort (A7 spec §6).
    @Test("A7: duty failure does not abort the maintenance cycle")
    func a7DutyFailureDoesNotAbortCycle() async throws {
        try await withSharedIntellectusLock {
            let duty = FakeFailingHealthDuty()
            let reader = FakeMaintenanceReader(active: [drawer(id: "d-1", filedAt: maintenanceT0)])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink, performanceHealthDuty: duty)
            try await d.registerMaintenancePolicy(decayWindowSeconds: 999_999)

            // triggerMaintenanceCycle(now:) must return normally despite the duty throwing.
            let report = try await d.triggerMaintenanceCycle(now: maintenanceT0)

            // Duty was called (it just failed).
            let calls = await duty.callCount
            #expect(calls == 1, "duty must have been called before its error was caught")

            // Cycle completed: diary entry written, report returned with expected timestamp.
            let diaryCount = await sink.diaryCount()
            #expect(diaryCount == 1, "diary entry must be written even when duty throws")
            // tickedAt confirms the cycle ran to completion (it is set before the duty gate).
            #expect(report.tickedAt == maintenanceT0, "cycle must have completed and recorded the cycle timestamp")
        }
    }

}
