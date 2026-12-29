// SensitivityLinkReviewGateTests.swift: the suite and its moot_link_memories cases.
// moot_review_tunnel cases: SensitivityLinkReviewGateTests+ReviewTunnel.swift;
// the harness: SensitivityLinkReviewGateTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// Sensitivity ceiling gate for moot_link_memories and moot_review_tunnel, the
/// two tunnel-writing verbs (update, withdraw, erase, confirm and move are
/// covered by SensitivityWriteGateTests).
///
/// moot_link_memories: gatedDrawer resolves each endpoint through the ceiling;
/// absent and above-ceiling endpoints produce the same notFoundRefusal.
///
/// moot_review_tunnel: refuses when the tunnel's own sensitivity exceeds the ceiling,
/// and when a known far-endpoint drawer exceeds it. These are the two checks that
/// `loadTunnels` applies to reads.
@Suite("Sensitivity write gate — moot_link_memories and moot_review_tunnel", .serialized)
struct SensitivityLinkReviewGateTests {

    // MARK: - Restricted endpoint refuses; tunnel count unchanged

    /// Both endpoints resolve through the caller's sensitivity ceiling; a restricted
    /// endpoint is indistinguishable from a missing one. The link is refused with
    /// memory_not_found and no tunnel is written.
    @Test(
        "gate blocks link when endpoint is above ceiling",
        arguments: ["from_id", "to_id"] as [String]
    )
    func gateLinkRestrictedEndpoint(restrictedPosition: String) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-gate1-\(restrictedPosition)")
        let handle = try await openEstate(in: kit, owner: owner)

        // One restricted endpoint (above the default .elevated ceiling),
        // one normal endpoint (within the ceiling).
        let restricted = try await seedDrawer(
            "restricted endpoint — link must be blocked",
            sensitivity: .restricted,
            in: handle, kit: kit)
        let normal = try await seedDrawer(
            "normal endpoint — within ceiling",
            in: handle, kit: kit)

        let countBefore = try await tunnelCount(in: handle, kit: kit)

        let (fromID, toID): (String, String) = restrictedPosition == "from_id"
            ? (restricted.id, normal.id)
            : (normal.id, restricted.id)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(fromID),
                "to_id": .string(toID),
                "relationship": .string("relates"),
            ])
        )

        #expect(isError(result),
            "link with restricted \(restrictedPosition) must be blocked; got: \(result)")

        let err = try #require(errorObject(result),
            "refusal must carry a structured error object")
        #expect(err["code"]?.stringValue == "memory_not_found",
            "code must be memory_not_found; got: \(String(describing: err["code"]))")
        #expect(err["retryable"]?.boolValue == false,
            "memory_not_found must be non-retryable")

        // No edge was written.
        let countAfter = try await tunnelCount(in: handle, kit: kit)
        #expect(countAfter == countBefore,
            "refused link must not write a tunnel; count before: \(countBefore), after: \(countAfter)")
    }

    // MARK: - Oracle closure: restricted endpoint matches a nonexistent UUID

    /// Oracle-closure proof: the refusal for a restricted endpoint is byte-identical
    /// to the refusal for a freshly generated nonexistent UUID, for both endpoint
    /// positions. A gate that covers only one position is half a gate.
    @Test(
        "oracle closure: restricted endpoint and nonexistent UUID produce identical refusals",
        arguments: ["from_id", "to_id"] as [String]
    )
    func oracleClosureLinkRestrictedEqualsNonexistent(restrictedPosition: String) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-oracle-\(restrictedPosition)")
        let handle = try await openEstate(in: kit, owner: owner)

        let restricted = try await seedDrawer(
            "restricted oracle test",
            sensitivity: .restricted,
            in: handle, kit: kit)
        let normal = try await seedDrawer(
            "normal oracle test",
            in: handle, kit: kit)
        let nonexistent = UUID()

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let (fromRestricted, toRestricted): (String, String) = restrictedPosition == "from_id"
            ? (restricted.id, normal.id)
            : (normal.id, restricted.id)
        let (fromNonexistent, toNonexistent): (String, String) = restrictedPosition == "from_id"
            ? (nonexistent.uuidString, normal.id)
            : (normal.id, nonexistent.uuidString)

        let restrictedResponse = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object(["from_id": .string(fromRestricted), "to_id": .string(toRestricted), "relationship": .string("relates")])
        )
        let nonexistentResponse = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object(["from_id": .string(fromNonexistent), "to_id": .string(toNonexistent), "relationship": .string("relates")])
        )

        let restrictedErr = try #require(errorObject(restrictedResponse),
            "restricted refusal must carry a structured error object")
        let nonexistentErr = try #require(errorObject(nonexistentResponse),
            "nonexistent refusal must carry a structured error object")

        #expect(restrictedErr["code"]?.stringValue == nonexistentErr["code"]?.stringValue,
            "\(restrictedPosition): restricted and nonexistent must produce the same code")
        #expect(restrictedErr["message"]?.stringValue == nonexistentErr["message"]?.stringValue,
            "\(restrictedPosition): restricted and nonexistent must produce the same message")
        #expect(restrictedErr["retryable"]?.boolValue == nonexistentErr["retryable"]?.boolValue,
            "\(restrictedPosition): restricted and nonexistent must produce the same retryable flag")
    }

    // MARK: - Proposed link is gated identically

    /// The proposed-edge path is gated before the proposed/active branch, so a
    /// proposed link to a restricted endpoint refuses exactly like an active one.
    @Test func proposedLinkGatedIdenticallyToActiveLinkFromID() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-proposed-from")
        let handle = try await openEstate(in: kit, owner: owner)

        let restricted = try await seedDrawer(
            "restricted — proposed link must also be blocked",
            sensitivity: .restricted,
            in: handle, kit: kit)
        let normal = try await seedDrawer(
            "normal proposed target",
            in: handle, kit: kit)

        let countBefore = try await tunnelCount(in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(restricted.id),
                "to_id": .string(normal.id),
                "relationship": .string("relates"),
                "proposed": .bool(true),
            ])
        )

        #expect(isError(result),
            "proposed link with restricted from_id must be blocked; got: \(result)")

        let err = try #require(errorObject(result))
        #expect(err["code"]?.stringValue == "memory_not_found",
            "proposed link refusal must use memory_not_found code; got: \(String(describing: err["code"]))")

        let countAfter = try await tunnelCount(in: handle, kit: kit)
        #expect(countAfter == countBefore,
            "refused proposed link must not write a tunnel; count before: \(countBefore), after: \(countAfter)")
    }

    // MARK: - Link between readable rows still succeeds

    /// Green-side verification: the gate does not over-block. A link between
    /// two normal-sensitivity rows (within the default .elevated ceiling) must
    /// succeed and write exactly one tunnel.
    ///
    /// This guards against the gate being implemented as a blanket block rather
    /// than a ceiling check.
    @Test func linkBetweenReadableRowsSucceeds() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-gate6")
        let handle = try await openEstate(in: kit, owner: owner)

        let source = try await seedDrawer("normal source", in: handle, kit: kit)
        let target = try await seedDrawer("normal target", in: handle, kit: kit)

        let countBefore = try await tunnelCount(in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(source.id),
                "to_id": .string(target.id),
                "relationship": .string("relates"),
            ])
        )

        #expect(!isError(result),
            "link between normal rows must succeed; got: \(result)")

        let countAfter = try await tunnelCount(in: handle, kit: kit)
        #expect(countAfter == countBefore + 1,
            "successful link must write exactly one tunnel; count before: \(countBefore), after: \(countAfter)")
    }
}

extension SensitivityLinkReviewGateTests {
    private func tunnelCount(in handle: EstateHandle, kit: GeniusLocusKit) async throws -> Int {
        try await kit.allTunnels(in: handle).count
    }
}
