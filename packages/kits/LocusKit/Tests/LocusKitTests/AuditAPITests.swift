import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

/// Tests for `Estate.auditTrail(rowID:)` and `Estate.bitmapState(rowID:asOf:)`.
/// State evolves in ingest-HLC order (single-maker HLC and event integrity;
/// wall-clock is not a fold/ordering axis), so there is no cross-row wall-clock
/// window form. A freshly captured drawer's trail starts with a sealed genesis
/// event for the capture.
///
/// These exercise the typed audit surface. `auditTrail` returns
/// sealed `AuditEvent` rows from `audit_log`; `bitmapState` delegates
/// to `AuditLogFold.projectStateAt` (the substrate primitive) to
/// reconstruct bitmap state at any past HLC.
@Suite("Estate audit and history API — spec § 7.8.7", .scratchDirectory)
struct AuditAPITests {

    /// Build a fresh estate on a unique temp path. Mirrors the helper
    /// in `EstateVerbTests` — keeping a local copy avoids cross-file
    /// test fixture coupling.
    private func makeEstate() async throws -> (Estate, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-audit-tests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let estate = try await Estate.create(storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        return (estate, path)
    }

    private func sampleFrame(content: String = "audit row") -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6"
        )
    }

    // MARK: - auditTrail(rowID:)

    @Test("auditTrail(rowID:) after capture returns the genesis capture event")
    func auditTrail_afterCapture_hasGenesisEvent() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let events = try await estate.auditTrail(rowID: drawer.id)
        #expect(events.count == 1)
        #expect(events.first?.verb == "capture")
    }

    @Test("auditTrail(rowID:) after capture + withdraw returns two events: capture then retract")
    func auditTrail_afterWithdraw_genesisPlusRetract() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.withdraw(rowID: drawer.id, reason: "test withdraw", now: TestInstant.now)
        let events = try await estate.auditTrail(rowID: drawer.id)
        #expect(events.count == 2)
        guard events.count == 2 else { return }
        // events[0] = capture (genesis). events[1] = withdraw (verb retract).
        #expect(events[0].verb == "capture")
        #expect(events[1].verb == "retract")
        #expect(events[1].afterBitmaps.adjective & 0x3F == Int64(State.withdrawn.rawValue))
    }

    @Test("auditTrail(rowID:) for capture + withdraw is HLC-ordered ascending")
    func auditTrail_capturePlusWithdraw_orderedAscending() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.withdraw(rowID: drawer.id, reason: "first", now: TestInstant.now)
        let events = try await estate.auditTrail(rowID: drawer.id)
        // Capture (genesis) then withdraw, in HLC order. This test does not
        // use _setAdjective, which writes its own audit row.
        #expect(events.count == 2)
        if events.count == 2 {
            #expect(events[0].hlc < events[1].hlc)
        }
    }

    // MARK: - bitmapState(rowID:asOf:)

    @Test("bitmapState(rowID:asOf:) at the capture HLC matches the live drawer bitmap")
    func bitmapState_atGenesis_matchesLive() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        // The genesis event makes this reconstruction possible. Fold as
        // of the capture HLC; with no mutations on top, it equals the
        // live drawer bitmap.
        let events = try await estate.auditTrail(rowID: drawer.id)
        guard let capHLC = events.first?.hlc else { return }
        let state = try await estate.bitmapState(rowID: drawer.id, asOf: capHLC)
        #expect(state.adjectiveBitmap == drawer.adjectiveBitmap)
        // AuditGate.admit includes all declared vocabulary slots in the capture
        // event's afterBitmaps.operational. AuditLogFold reconstruction therefore
        // matches live storage exactly — no masking required.
        #expect(state.operationalBitmap == drawer.operationalBitmap)
        #expect(state.provenanceBitmap == drawer.provenance)
    }

    @Test("bitmapState(rowID:asOf:) reconstructs the pre-withdraw active state from the audit log fold")
    func bitmapState_atGenesisHLC_isActiveBeforeWithdraw() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        // Capture the genesis event's HLC (the moment of remembering),
        // then withdraw. Folding as of the genesis HLC yields the
        // pre-withdraw active state — the genesis event is what makes
        // this reconstruction possible at all.
        let before = try await estate.auditTrail(rowID: drawer.id)
        guard let capHLC = before.first?.hlc else { return }
        try await estate.withdraw(rowID: drawer.id, reason: "after genesis", now: TestInstant.now)
        let state = try await estate.bitmapState(rowID: drawer.id, asOf: capHLC)
        // State occupies the low 6 bits (mask 0x3F). Active = 0.
        #expect(state.adjectiveBitmap & 0x3F == 0)
    }

    @Test("bitmapState(rowID:asOf:) before the genesis HLC throws drawerNotFound")
    func bitmapState_beforeGenesis_throws() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        // An HLC strictly before any event (physical=0). The fold finds
        // no events at or before this asOf → DrawerNotFound (the row
        // had no state yet at that point).
        let beforeAny = HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)
        await #expect(throws: LocusKitError.drawerNotFound(id: drawer.id)) {
            _ = try await estate.bitmapState(rowID: drawer.id, asOf: beforeAny)
        }
    }

    // MARK: - Audit-write atomicity
    //
    // captureDrawer (through gatedCaptureBody) and mutateState write the
    // projection row and append the audit event in one source transaction.
    // These tests cover the success path. Audit-failure rollback is covered
    // in CascadeRollbackTests.cascade_refused_flip_rolls_back, which refuses
    // the late predecessor supersede audit and checks that every source write
    // of the capture rolls back.

    @Test("capture: projection row and audit event both present after transactional capture")
    func capture_atomic_projectionRowAndAuditEvent_bothPresent() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))

        // Both the projection row (via getDrawers) and the audit event
        // (via auditTrail) must be present — they land in one transaction.
        let loaded = try await estate.getDrawers(ids: [drawer.id]).first
        #expect(loaded != nil, "drawer projection row must be present after capture")

        let events = try await estate.auditTrail(rowID: drawer.id)
        #expect(events.count == 1, "exactly one audit event (genesis) must be present")
        #expect(events.first?.verb == "capture")
    }

    @Test("mutate: projection row update and audit event both present after transactional mutation")
    func mutate_atomic_projectionRowUpdateAndAuditEvent_bothPresent() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(sampleFrame(), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.withdraw(rowID: drawer.id, reason: "atomicity test", now: TestInstant.now)

        // The updated projection row (Withdrawn state) and the new audit
        // event (verb=retract) must both be present — they land in one
        // transaction (mutateState wraps update + auditLog.append).
        let loaded = try await estate.getDrawers(ids: [drawer.id]).first
        #expect(loaded != nil, "drawer projection row must be present after mutation")
        // Low 6 bits of adjectiveBitmap encode State. State.withdrawn.rawValue = 18.
        let stateRaw = (loaded?.adjectiveBitmap ?? 0) & 0x3F
        #expect(stateRaw == Int64(State.withdrawn.rawValue),
                "projection row must reflect the Withdrawn state after mutation")

        let events = try await estate.auditTrail(rowID: drawer.id)
        #expect(events.count == 2, "capture + retract events must both be present")
        #expect(events.last?.verb == "retract")
    }
}
