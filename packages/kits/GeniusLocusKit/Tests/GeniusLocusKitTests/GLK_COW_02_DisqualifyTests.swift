import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// Branch disqualification marker — GLK-COW-02.
///
/// A disqualified branch keeps its `.active` status and its rows. The marker
/// is the stored reason itself: `disqualificationReason` is nil until
/// `disqualify(reason:)` succeeds, and `isDisqualified` is computed from it.
/// `glkPromoteBranch` and `glkMergeDrawers` refuse a disqualified branch with
/// `GeniusLocusKitError.branchDisqualified`, and only `discard(now:)` clears the
/// marker. Rust twin: the `branches/disqualify_tests.rs` tests with the same snake_case names.
///
/// Error vectors use `do` / `catch let error as GeniusLocusKitError` and match
/// the case and its payload. This is the PromotionTargetTests pattern.
@Suite("Branch disqualification")
struct GLK_COW_02_DisqualifyTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Helpers

    /// The reason every vector disqualifies with. Same constant as the Rust twin.
    let lossReason = "silent concept loss: 2 concepts dropped"

    /// Open a fresh in-memory estate through GeniusLocusKit, as the sibling COW tests do.
    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: "test-owner")
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: credentials, now: fixedReferenceTime)
        return (kit, handle)
    }

    /// Capture one drawer into a branch. The branch is derived before the
    /// capture, so the row is branch-new and promotion or merge would carry it.
    func captureInBranch(_ branch: any BranchHandle, content: String) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "disqualify-tests",
            latticeAnchor: .udc("000"),
            addedBy: "disqualify-tests",
            embeddingModelID: "test-model-v1"
        )
        return try await branch.capture(frame, now: Self.writeInstant.addingTimeInterval(1))
    }

    /// Recall every active parent drawer. `.full` hydration is required so
    /// `content` is populated for the content-equality checks below.
    func recallAll(kit: GeniusLocusKit, handle: EstateHandle) async throws -> [Drawer] {
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        return try await kit.recall(handle, frame, now: Self.writeInstant.addingTimeInterval(1))
    }
}
