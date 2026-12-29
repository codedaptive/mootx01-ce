// SensitivityLinkReviewGateTests+ReviewTunnel.swift: moot_review_tunnel refuses an
// above-ceiling tunnel or far endpoint, indistinguishably from a missing tunnel.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension SensitivityLinkReviewGateTests {

    // MARK: - review_tunnel on an above-ceiling tunnel refuses; state unchanged

    /// The review of a restricted tunnel is refused and the tunnel's state is unchanged.
    @Test func reviewTunnelAboveCeilingTunnelRefuses() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-gate4")
        let handle = try await openEstate(in: kit, owner: owner)

        // Seed a restricted source drawer so the tunnel inherits .restricted sensitivity.
        let source = try await seedDrawer(
            "restricted source — tunnel inherits restricted",
            sensitivity: .restricted,
            in: handle, kit: kit)
        let target = try await seedDrawer(
            "normal target for restricted tunnel",
            in: handle, kit: kit)

        // Capture the tunnel through GLK's `captureTunnel` verb, bypassing the ARIA write gate.
        let tunnel = try await seedTunnel(from: source, to: target, in: handle, kit: kit)
        // Verify the tunnel's own sensitivity reflects the source's .restricted level.
        #expect(tunnel.adjectiveSensitivity == .restricted,
            "tunnel seeded from a .restricted source must have .restricted own sensitivity")

        // Record tunnel state before the refused call.
        // #require both rows so an absent fixture fails loudly instead of
        // passing silently through nil == nil comparisons.
        let tunnelBefore = try #require(
            try await kit.getTunnel(in: handle, id: tunnel.id),
            "fixture tunnel must exist in the estate before the refused call")

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(tunnel.id),
                "decision": .string("endorse"),
            ])
        )

        #expect(isError(result),
            "review_tunnel endorse on a restricted tunnel must be blocked; got: \(result)")

        // State must be unchanged: compare the full tunnel row (Tunnel is Equatable).
        let tunnelAfter = try #require(
            try await kit.getTunnel(in: handle, id: tunnel.id),
            "tunnel must still exist after the refused review call")
        #expect(tunnelAfter.lifecycle == tunnelBefore.lifecycle,
            "refused review must not change tunnel lifecycle")
        #expect(tunnelAfter.ext == tunnelBefore.ext,
            "refused review must not change tunnel ext / review ledger")
        #expect(tunnelAfter.adjectiveBitmap == tunnelBefore.adjectiveBitmap,
            "refused review must not change tunnel adjective bitmap")
    }

    // MARK: - Oracle closure: above-ceiling tunnel matches a nonexistent tunnel id

    /// The refusal for an above-ceiling tunnel must be byte-identical to the
    /// refusal for a freshly generated nonexistent tunnel UUID, so the caller
    /// cannot distinguish the two cases.
    @Test func reviewTunnelOracleClosureAboveCeilingEqualsNonexistent() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-gate4b")
        let handle = try await openEstate(in: kit, owner: owner)

        let source = try await seedDrawer(
            "restricted source for oracle closure",
            sensitivity: .restricted,
            in: handle, kit: kit)
        let target = try await seedDrawer(
            "normal target for oracle closure",
            in: handle, kit: kit)
        let tunnel = try await seedTunnel(from: source, to: target, in: handle, kit: kit)
        let nonexistentTunnelID = UUID()

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let restrictedResponse = try await dispatcher.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(tunnel.id),
                "decision": .string("endorse"),
            ])
        )
        let nonexistentResponse = try await dispatcher.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(nonexistentTunnelID.uuidString),
                "decision": .string("endorse"),
            ])
        )

        let restrictedErr = try #require(errorObject(restrictedResponse),
            "above-ceiling tunnel refusal must carry a structured error object")
        let nonexistentErr = try #require(errorObject(nonexistentResponse),
            "nonexistent tunnel refusal must carry a structured error object")

        #expect(restrictedErr["code"]?.stringValue == nonexistentErr["code"]?.stringValue,
            "above-ceiling and nonexistent must produce the same code")
        #expect(restrictedErr["message"]?.stringValue == nonexistentErr["message"]?.stringValue,
            "above-ceiling and nonexistent must produce the same message")
        #expect(restrictedErr["retryable"]?.boolValue == nonexistentErr["retryable"]?.boolValue,
            "above-ceiling and nonexistent must produce the same retryable flag")
    }

    // MARK: - Review gate: per-check isolators

    /// Isolates the far-endpoint check of the review gate: refuses a tunnel whose
    /// own stamped sensitivity is within the ceiling but whose far-endpoint drawer
    /// is above it (`AriaV2MemoryMutations.review`, far-endpoint loop).
    ///
    /// Fixture design: both endpoints are seeded .normal so the tunnel's stamped
    /// sensitivity is .normal (within the default .elevated ceiling). The stamp
    /// assertion on the stored row is load-bearing: it confirms the own-sensitivity
    /// check cannot fire. Only then is the target endpoint raised to .restricted via
    /// correctSensitivity, ensuring the only path to refusal is the far-endpoint
    /// check. Deleting the far-endpoint loop while keeping the own-sensitivity check
    /// makes this test RED and the own-sensitivity isolator GREEN.
    @Test func reviewTunnelFarEndpointAboveCeilingRefuses() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-gate5")
        let handle = try await openEstate(in: kit, owner: owner)

        // Both endpoints .normal so the tunnel stamp is .normal (within the ceiling).
        let source = try await seedDrawer(
            "normal source — tunnel stamp will be normal",
            sensitivity: .normal,
            in: handle, kit: kit)
        let target = try await seedDrawer(
            "normal target — raised to restricted after capture",
            sensitivity: .normal,
            in: handle, kit: kit)

        // Capture the tunnel while both endpoints are .normal.
        var frame = TunnelCaptureFrame(
            sourceWing: "slrg-wing", sourceRoom: "slrg-room",
            targetWing: "slrg-wing", targetRoom: "slrg-room",
            label: "relates", addedBy: "slrg-tests",
            sourceDrawerId: source.id, targetDrawerId: target.id, kind: .references)
        frame.lifecycle = .proposed
        let captured = try await kit.captureTunnel(handle, frame, now: Self.fixtureCaptureInstant)

        // Read back the stored row and assert on the DB-stamped sensitivity.
        // This assertion is load-bearing: if the stamp is above .elevated the
        // fixture is wrong and the test would prove nothing about far-endpoint
        // isolation (the own-sensitivity check would fire instead).
        let tunnel = try #require(
            try await kit.getTunnel(in: handle, id: captured.id),
            "tunnel must exist immediately after capture")
        #expect(tunnel.adjectiveSensitivity == .normal,
            "tunnel stamped from two .normal endpoints must be .normal; got: \(tunnel.adjectiveSensitivity)")

        // Raise the target endpoint above the ceiling. The tunnel's own stamp
        // remains .normal, so only the far-endpoint check can cause the refusal;
        // the own-sensitivity check cannot fire.
        try await kit.mutate(handle, MutateFrame(
            rowID: target.id, kind: .correctSensitivity(.restricted)), now: Self.fixtureCaptureInstant)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(captured.id),
                "decision": .string("endorse"),
            ])
        )

        #expect(isError(result),
            "review_tunnel endorse must be blocked when the far endpoint is .restricted and the tunnel stamp is .normal; got: \(result)")

        let err = try #require(errorObject(result))
        #expect(err["code"]?.stringValue == "mutation_unavailable",
            "far-endpoint gate must use mutation_unavailable code; got: \(String(describing: err["code"]))")
    }

    /// Isolates the own-sensitivity check of the review gate: refuses a tunnel whose
    /// own stamped sensitivity exceeds the ceiling, even after every far-endpoint
    /// drawer has been corrected to within the ceiling (`AriaV2MemoryMutations.review`,
    /// own-sensitivity guard).
    ///
    /// Fixture design: source is seeded .restricted so the tunnel stamp is
    /// .restricted. The stamp assertion on the stored row is load-bearing: it
    /// confirms the tunnel stamp does exceed the ceiling. Both endpoints are then
    /// corrected to .normal via correctSensitivity. In this fixture the correction
    /// leaves the stored tunnel stamp unchanged, so the tunnel remains .restricted.
    /// With all endpoints within the ceiling, the far-endpoint check cannot fire;
    /// only the stored stamp triggers the refusal. Deleting the own-sensitivity check
    /// while keeping the far-endpoint loop makes this test RED and the far-endpoint
    /// isolator GREEN.
    @Test func reviewTunnelOwnSensitivityAboveCeilingRefuses() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "slrg-gate5b")
        let handle = try await openEstate(in: kit, owner: owner)

        // Source .restricted so the tunnel stamp is .restricted (max of endpoints).
        let source = try await seedDrawer(
            "restricted source — tunnel stamp will be restricted",
            sensitivity: .restricted,
            in: handle, kit: kit)
        let target = try await seedDrawer(
            "normal target",
            sensitivity: .normal,
            in: handle, kit: kit)

        // Capture the tunnel while source is .restricted.
        var frame = TunnelCaptureFrame(
            sourceWing: "slrg-wing", sourceRoom: "slrg-room",
            targetWing: "slrg-wing", targetRoom: "slrg-room",
            label: "relates", addedBy: "slrg-tests",
            sourceDrawerId: source.id, targetDrawerId: target.id, kind: .references)
        frame.lifecycle = .proposed
        let captured = try await kit.captureTunnel(handle, frame, now: Self.fixtureCaptureInstant)

        // Read back the stored row and assert on the DB-stamped sensitivity.
        // This assertion is load-bearing: if the stamp is not .restricted the
        // fixture is wrong and the test would not isolate the own-sensitivity check.
        let tunnel = try #require(
            try await kit.getTunnel(in: handle, id: captured.id),
            "tunnel must exist immediately after capture")
        #expect(tunnel.adjectiveSensitivity == .restricted,
            "tunnel stamped from a .restricted source must be .restricted; got: \(tunnel.adjectiveSensitivity)")

        // Lower both endpoints to .normal. In this fixture the correction leaves the
        // stored tunnel stamp unchanged, so it remains .restricted and is the only
        // remaining trigger. The far-endpoint check cannot fire because both endpoints
        // are now .normal (within the default .elevated ceiling).
        try await kit.mutate(handle, MutateFrame(
            rowID: source.id, kind: .correctSensitivity(.normal)), now: Self.fixtureCaptureInstant)
        try await kit.mutate(handle, MutateFrame(
            rowID: target.id, kind: .correctSensitivity(.normal)), now: Self.fixtureCaptureInstant)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(captured.id),
                "decision": .string("endorse"),
            ])
        )

        #expect(isError(result),
            "review_tunnel endorse must be blocked when the tunnel's own stamp is .restricted even after both endpoints are .normal; got: \(result)")

        let err = try #require(errorObject(result))
        #expect(err["code"]?.stringValue == "mutation_unavailable",
            "own-sensitivity gate must use mutation_unavailable code; got: \(String(describing: err["code"]))")
    }

    /// Seed a tunnel through GLK's `captureTunnel` verb, bypassing the ARIA write-gate.
    /// Returns the STORED Tunnel (read back through `getTunnel`) so callers can
    /// assert on the sensitivity that was actually stamped into the DB.
    /// `captureTunnel` returns the tier `addTunnel` stamped from the endpoint drawers;
    /// the read-back is the check against the stored row.
    @discardableResult
    private func seedTunnel(
        from source: Drawer,
        to target: Drawer,
        in handle: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Tunnel {
        var frame = TunnelCaptureFrame(
            sourceWing: "slrg-wing", sourceRoom: "slrg-room",
            targetWing: "slrg-wing", targetRoom: "slrg-room",
            label: "relates", addedBy: "slrg-tests",
            sourceDrawerId: source.id, targetDrawerId: target.id, kind: .references)
        // `.proposed` lifecycle: `GeniusLocusKit.endorseTunnel` refuses any tunnel that
        // is not proposed ("only a proposed tunnel can be endorsed", thrown in
        // `endorseTunnel`), and that refusal would mask whether the sensitivity gate
        // fired.
        frame.lifecycle = .proposed
        let captured = try await kit.captureTunnel(handle, frame, now: Self.fixtureCaptureInstant)
        // Read back to get the stored row with endpoint-derived sensitivity stamped.
        return try await kit.getTunnel(in: handle, id: captured.id) ?? captured
    }
}
