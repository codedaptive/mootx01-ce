// MutateMutationKindTests+S40CorrectionsRefused.swift
// The S-40 tests of MutateMutationKindTests: adjective corrections refused on a non-active drawer.
// Over 150 lines: one behaviour's tests with the private fixtures only they use.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - S-40: adjective corrections refused on a non-active drawer
    //
    // The correctSensitivity, correctExportability and correctTrust arms of
    // Estate.mutate admit only an active drawer (state raw adjectiveBitmap & 63
    // is 0). On any other state they refuse before the store and AuditGate are
    // reached, whatever the value, held or different, and write nothing. The
    // refusal is disciplineViolation(from: raw, to: raw, reason: "adjective
    // correction refused: the drawer is not active").

    /// Raw state write for fixtures. Neither the verbs nor `_setAdjective` reach
    /// `.pending`: the gated column write excludes the state slot, so the state
    /// bits are written straight to storage, as CascadeRollbackTests and
    /// CaptureHeadOrderTests do.
    private func stageRawState(_ state: State, drawer: Drawer, storage: any Storage) async throws {
        let bitmap = (drawer.adjectiveBitmap & ~Int64(63)) | Int64(state.rawValue)
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    /// A drawer staged in `.pending`: captured active, then moved by a raw state write.
    private func capturePending(in estate: Estate, storage: any Storage) async throws -> Drawer {
        let drawer = try await captureActive(in: estate)
        try await stageRawState(.pending, drawer: drawer, storage: storage)
        #expect(try await peek(estate, id: drawer.id).state == .pending, "fixture: drawer staged pending")
        return drawer
    }

    /// A drawer staged in `.contested` through the `.contest` verb.
    private func captureContested(in estate: Estate) async throws -> Drawer {
        let drawer = try await captureActive(in: estate)
        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .contested, "fixture: drawer contested")
        return drawer
    }

    /// Checks the three adjective axes a fixture holds before any correction is
    /// tried, so each refusal is judged against the value the drawer really has.
    private func expectHeldAxes(
        _ estate: Estate, id: String, label: String,
        sensitivity: AdjectiveSensitivity, exportability: AdjectiveExportability, trust: Trust
    ) async throws {
        let drawer = try await peek(estate, id: id)
        #expect(drawer.adjectiveSensitivity == sensitivity, "\(label): fixture holds sensitivity \(sensitivity)")
        #expect(drawer.exportability == exportability, "\(label): fixture holds exportability \(exportability)")
        #expect(drawer.trust == trust, "\(label): fixture holds trust \(trust)")
    }

    /// The bitmaps and audit count a refused correction must leave as they were.
    private struct WriteBaseline {
        let adjective: Int64
        let operational: Int64
        let provenance: Int64
        let auditCount: Int
    }

    private func writeBaseline(_ estate: Estate, id: String) async throws -> WriteBaseline {
        let drawer = try await peek(estate, id: id)
        return WriteBaseline(
            adjective: drawer.adjectiveBitmap,
            operational: drawer.operationalBitmap,
            provenance: drawer.provenance,
            auditCount: try await estate._auditEventCount(rowID: id))
    }

    /// Run one correction on drawer `id`, which is in `state`, and check the S-40
    /// refusal: the exact disciplineViolation, and nothing written. The baseline is
    /// taken immediately before the call, so each call in a sequence is judged alone.
    private func expectCorrectionRefused(
        _ kind: MutationKind, id: String, state: State, estate: Estate, label: String
    ) async throws {
        let before = try await writeBaseline(estate, id: id)
        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: id, kind: kind, now: TestInstant.now)
        }
        #expect(
            thrown == LocusKitError.disciplineViolation(
                from: state.rawValue, to: state.rawValue,
                reason: "adjective correction refused: the drawer is not active"),
            "\(label): exact S-40 refusal, got \(String(describing: thrown))")
        let after = try await writeBaseline(estate, id: id)
        #expect(after.adjective == before.adjective, "\(label): adjectiveBitmap unchanged")
        #expect(after.operational == before.operational, "\(label): operationalBitmap unchanged")
        #expect(after.provenance == before.provenance, "\(label): provenance unchanged")
        #expect(after.auditCount == before.auditCount, "\(label): no audit event appended")
    }

    /// Pending drawer, correction with the held values (normal, private_, verbatim).
    @Test
    func correctionOnAPendingDrawerIsRefusedWithTheHeldValue() async throws {
        let (estate, storage) = try await makeEstateWithStorage()
        let drawer = try await capturePending(in: estate, storage: storage)
        try await expectHeldAxes(estate, id: drawer.id, label: "pending",
                                 sensitivity: .normal, exportability: .private_, trust: .verbatim)
        try await expectCorrectionRefused(.correctSensitivity(.normal), id: drawer.id,
                                          state: .pending, estate: estate, label: "pending, sensitivity held")
        try await expectCorrectionRefused(.correctExportability(.private_), id: drawer.id,
                                          state: .pending, estate: estate, label: "pending, exportability held")
        try await expectCorrectionRefused(.correctTrust(.verbatim), id: drawer.id,
                                          state: .pending, estate: estate, label: "pending, trust held")
    }

    /// Pending drawer, correction with other values (elevated, public_, derived).
    @Test
    func correctionOnAPendingDrawerIsRefusedWithAnotherValue() async throws {
        let (estate, storage) = try await makeEstateWithStorage()
        let drawer = try await capturePending(in: estate, storage: storage)
        try await expectHeldAxes(estate, id: drawer.id, label: "pending",
                                 sensitivity: .normal, exportability: .private_, trust: .verbatim)
        try await expectCorrectionRefused(.correctSensitivity(.elevated), id: drawer.id,
                                          state: .pending, estate: estate, label: "pending, sensitivity other")
        try await expectCorrectionRefused(.correctExportability(.public_), id: drawer.id,
                                          state: .pending, estate: estate, label: "pending, exportability other")
        try await expectCorrectionRefused(.correctTrust(.derived), id: drawer.id,
                                          state: .pending, estate: estate, label: "pending, trust other")
    }

    /// Contested drawer, correction with the held values (normal, private_, verbatim).
    @Test
    func correctionOnAContestedDrawerIsRefusedWithTheHeldValue() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureContested(in: estate)
        try await expectHeldAxes(estate, id: drawer.id, label: "contested",
                                 sensitivity: .normal, exportability: .private_, trust: .verbatim)
        try await expectCorrectionRefused(.correctSensitivity(.normal), id: drawer.id,
                                          state: .contested, estate: estate, label: "contested, sensitivity held")
        try await expectCorrectionRefused(.correctExportability(.private_), id: drawer.id,
                                          state: .contested, estate: estate, label: "contested, exportability held")
        try await expectCorrectionRefused(.correctTrust(.verbatim), id: drawer.id,
                                          state: .contested, estate: estate, label: "contested, trust held")
    }

    /// Contested drawer, correction with other values (elevated, public_, derived).
    @Test
    func correctionOnAContestedDrawerIsRefusedWithAnotherValue() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureContested(in: estate)
        try await expectHeldAxes(estate, id: drawer.id, label: "contested",
                                 sensitivity: .normal, exportability: .private_, trust: .verbatim)
        try await expectCorrectionRefused(.correctSensitivity(.elevated), id: drawer.id,
                                          state: .contested, estate: estate, label: "contested, sensitivity other")
        try await expectCorrectionRefused(.correctExportability(.public_), id: drawer.id,
                                          state: .contested, estate: estate, label: "contested, exportability other")
        try await expectCorrectionRefused(.correctTrust(.derived), id: drawer.id,
                                          state: .contested, estate: estate, label: "contested, trust other")
    }

    /// Accepted drawer, correction with the held values (normal, private_, canonical).
    @Test
    func correctionOnAnAcceptedDrawerIsRefusedWithTheHeldValue() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureAccepted(in: estate)
        try await expectHeldAxes(estate, id: drawer.id, label: "accepted",
                                 sensitivity: .normal, exportability: .private_, trust: .canonical)
        try await expectCorrectionRefused(.correctSensitivity(.normal), id: drawer.id,
                                          state: .accepted, estate: estate, label: "accepted, sensitivity held")
        try await expectCorrectionRefused(.correctExportability(.private_), id: drawer.id,
                                          state: .accepted, estate: estate, label: "accepted, exportability held")
        try await expectCorrectionRefused(.correctTrust(.canonical), id: drawer.id,
                                          state: .accepted, estate: estate, label: "accepted, trust held")
    }

    /// Accepted drawer, correction with other values. Each other value satisfies the
    /// accepted floors, so on an unfixed base the call is admitted and the red is the
    /// missing refusal: elevated is at most 16 (S-4), derived is trust raw 4 (S-1, raw 3-5).
    @Test
    func correctionOnAnAcceptedDrawerIsRefusedWithAnotherValue() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureAccepted(in: estate)
        try await expectHeldAxes(estate, id: drawer.id, label: "accepted",
                                 sensitivity: .normal, exportability: .private_, trust: .canonical)
        try await expectCorrectionRefused(.correctSensitivity(.elevated), id: drawer.id,
                                          state: .accepted, estate: estate, label: "accepted, sensitivity other")
        try await expectCorrectionRefused(.correctExportability(.public_), id: drawer.id,
                                          state: .accepted, estate: estate, label: "accepted, exportability other")
        try await expectCorrectionRefused(.correctTrust(.derived), id: drawer.id,
                                          state: .accepted, estate: estate, label: "accepted, trust other")
    }

    /// Withdrawn drawer: the held sensitivity, then other exportability, then other
    /// trust, in the same order as the Rust twin. The withdrawn state has no mutate
    /// edge, so each refusal is the same disciplineViolation, with from and to both
    /// the withdrawn raw.
    @Test
    func correctionOnAWithdrawnDrawerIsRefusedWithTheAgreedText() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        try await estate.withdraw(rowID: drawer.id, reason: "test", now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .withdrawn, "fixture: drawer withdrawn")
        try await expectHeldAxes(estate, id: drawer.id, label: "withdrawn",
                                 sensitivity: .normal, exportability: .private_, trust: .verbatim)
        try await expectCorrectionRefused(.correctSensitivity(.normal), id: drawer.id,
                                          state: .withdrawn, estate: estate, label: "withdrawn, sensitivity held")
        try await expectCorrectionRefused(.correctExportability(.public_), id: drawer.id,
                                          state: .withdrawn, estate: estate, label: "withdrawn, exportability other")
        try await expectCorrectionRefused(.correctTrust(.derived), id: drawer.id,
                                          state: .withdrawn, estate: estate, label: "withdrawn, trust other")
    }
}
