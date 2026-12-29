import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
// @testable import LocusKit grants access to Estate internals needed
// for scope-filter tests (e.g. Estate.capture with wing targeting).
@testable import LocusKit

/// GLK-FED-01 — grant-gated cross-estate federated read.
///
/// `federatedRecall(from:requestedBy:)` reads content from one
/// locally-open estate on behalf of another, refusing unless the source
/// estate holds an active, unexpired grant naming the requester as
/// grantee. These tests make the A-versus-C refusal
/// (federation disclosure controls, cookbook I-23)
/// executable: B answers A only from B-authored or B-to-A-granted
/// content; a read of C's content by A with no C-to-A grant is refused,
/// not silently empty.
///
/// All estates are local registry entries in one kit instance — this is
/// the locally-mediated federation layer, not a device-boundary crossing
/// (I-13). `now` is passed explicitly wherever grant expiry matters so
/// the assertions are deterministic and never sleep on a wall clock.
///
/// GRANT_BOUNDARY_001 — contentLevel enforcement (tests 7–9 and the unnumbered
/// withheld-count test, four tests):
/// `federatedRecall` applies the content-level sensitivity gate before
/// returning drawers. A grant with `contentLevel: 0` exposes only
/// normal-sensitivity rows; higher levels progressively admit elevated,
/// restricted, and secret rows. Enforcement is at the GLK layer —
/// these tests invoke `federatedRecall` directly with no ARIA surface
/// involved, verifying GLK is the primary enforcer.
///
/// GRANT-SCOPE-P1 — scope subtree enforcement (tests 10–14):
/// `federatedRecall` applies the scope subtree filter after the
/// content-level gate. The five `GrantScope` cases are: `.wholeEstate`
/// (pass-through), `.wing`, `.room`, `.latticeSubtree`, and `.singleRow`.
/// GLK is the primary enforcer; these tests call `federatedRecall`
/// directly with no ARIA surface, verifying GLK narrows correctly for
/// each scope case.
@Suite("Cross-estate federation")
struct CrossEstateFederationTests {
    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    // MARK: - Harness

    /// Open one fresh in-memory estate through `GeniusLocusKit`,
    /// returning its handle. Each call uses isolated storage, so the
    /// estates are mutually isolated with distinct estate UUIDs.
    func openEstate(
        in kit: GeniusLocusKit,
        owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        return try await kit.open(storage: storage, owner: owner, federate: true, now: fixedReferenceTime)
    }

    /// Capture one tagged drawer into the estate addressed by `handle`.
    func capture(
        into handle: EstateHandle,
        tag: String,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let estate = try await kit.estate(for: handle)
        return try await estate.capture(CaptureFrame(
            content: "content-\(tag)",
            channel: .typed,
            room: "room-\(tag)",
            latticeAnchor: .udc("004"),
            addedBy: "test",
            embeddingModelID: "model-v1"
        ), now: Self.captureNow)
    }

    /// A whole-estate grant naming `grantee` as grantee.
    func grantOptions(
        to grantee: EstateHandle,
        lifetime: GrantLifetime = .permanent,
        contentLevel: Int = 0
    ) -> GrantOptions {
        GrantOptions(
            granteeEstateID: grantee.estateUUID,
            scope: .wholeEstate,
            custodyMode: .mediated,
            lifetime: lifetime,
            contentLevel: contentLevel
        )
    }

    /// Recall with `.unconfirmed` so the default `.userConfirmed` prepend
    /// does not prune freshly-captured drawers (provenance == 0). This is
    /// the same frame the multi-estate fan-out tests use for the same reason.
    var unconfirmedFrame: RecallFrame {
        RecallFrame(filterChain: [.unconfirmed])
    }
}
