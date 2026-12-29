import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

/// Tests for `BitmapEvaluator` per spec § 7.9.
///
/// The evaluator compiles a `RecallFrame.filterChain` into the bitmap
/// operator primitives and applies them across a tiered pipeline:
/// default insertion → bitmap → structured → content → ordering, with
/// optional historical reconstruction at `frame.asOf`.
///
/// Tests use `captureAndConfirm` to file drawers that satisfy the
/// trust/sensitivity/state default-insertion gates unless a test is
/// specifically probing one of those defaults.
@Suite("BitmapEvaluator — filter compilation, evaluation, ordering (spec § 7.9)", .scratchDirectory)
struct EvaluatorTests {

    // MARK: - Fixtures

    func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-evaluator-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        return try await Estate.create(storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
    }

    /// Build a CaptureFrame with the boilerplate set. `room`, `content`,
    /// `lineage`, and `sensitivity` are the per-test variables.
    func frame(
        content: String = "row",
        room: RoomID = "r1",
        lineage: LineageID? = nil,
        sensitivity: AdjectiveSensitivity = .normal
    ) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6",
            sensitivity: sensitivity,
            kind: .prose,
            lineageID: lineage
        )
    }

    /// Capture a drawer and flip its confirmation to `.userConfirmed`
    /// for tests that explicitly exercise the confirmation axis.
    /// Cookbook §2.5: `.userConfirmed.rawValue = 1` at provenance
    /// confirmation bits 18–23, so `1 << 18 = 0x40000`.
    func captureAndConfirm(
        _ f: CaptureFrame, into estate: Estate,
        now: Date = Date(timeIntervalSince1970: 1_700_000_000)
    ) async throws -> Drawer {
        let d = try await estate.capture(f, now: now)
        try await estate._setProvenance(rowID: d.id, newProvenance: 0x40000)
        // Re-read so the returned Drawer reflects the post-mutation
        // provenance value the tests will read back through evaluator.
        return try await estate._peekDrawer(id: d.id) ?? d
    }

    /// Drain a RecallStream into a single `[Drawer]`.
    func drain(_ stream: RecallStream) async -> [Drawer] {
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }
        return rows
    }
}
