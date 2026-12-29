// CrossSpellingIDBindingTests+ReviewTunnelGate.swift: the review-tunnel endpoint gate refuses cross-spelled endpoints above the ceiling or naming no memory.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension CrossSpellingIDBindingTests {

    // MARK: - Review-tunnel endpoint gate

    @Test func reviewTunnelRefusesACrossSpelledEndpointAboveTheCeiling() async throws {
        let h = try await makeHarness("review-ceiling")
        let a = try await plantRustSpelled(Self.idA, content: "xspell review source", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell review far endpoint", in: h)
        // The tunnel names the far endpoint in the uppercase spelling while the
        // drawer is stored lowercase.
        let tunnelID = UUID().uuidString
        try await h.estate.addTunnel(tunnel(id: tunnelID, from: a, to: Self.idB.uuidString, lifecycle: .proposed))
        let before = try #require(try await h.kit.getTunnel(in: h.handle, id: tunnelID))
        #expect(before.targetDrawerId == Self.idB.uuidString && before.targetDrawerId != b,
                "the stored endpoint text is the uppercase spelling")
        #expect(before.adjectiveSensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue,
                "the tunnel's own tier must be under the ceiling so only the endpoint gate can refuse; got: \(before.adjectiveSensitivity)")

        // Raise the lowercase-stored far endpoint above the default ceiling,
        // below the surface, keeping its other adjective fields.
        let drawer = try await storedDrawer(b, in: h)
        let raised = (drawer.adjectiveBitmap & ~(Int64(0x3F) << 6))
            | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6)
        try await h.storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers",
                values: ["adjectiveBitmap": .bitmap(raised)],
                where: .eq(Column(table: "drawers", name: "id"), .text(b)))
        }
        #expect(try await storedDrawer(b, in: h).adjectiveSensitivity == .restricted)

        let result = try await call("moot_review_tunnel", [
            "tunnel_id": .string(tunnelID),
            "decision": .string("endorse"),
        ], in: h)

        #expect(isError(result), "an endpoint above the ceiling in the other spelling must refuse the review; got: \(result)")
        #expect(errorCode(result) == "mutation_unavailable", "got: \(String(describing: errorCode(result)))")
        let after = try #require(try await h.kit.getTunnel(in: h.handle, id: tunnelID))
        #expect(after == before, "the refused review must leave the tunnel unchanged")
    }

    @Test func reviewTunnelRefusesAnEndpointThatNamesNoMemory() async throws {
        let h = try await makeHarness("review-missing")
        let a = try await plantRustSpelled(Self.idA, content: "xspell review missing source", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell review missing target", in: h)
        let tunnelID = UUID().uuidString
        try await h.estate.addTunnel(tunnel(id: tunnelID, from: a, to: b, lifecycle: .proposed))
        // Remove the target row below the surface: the endpoint now names no memory.
        _ = try await h.storage.rowStore.delete(table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text(b)))
        #expect(try await rawDrawerRows(b, in: h).isEmpty)
        #expect(try await rawDrawerRows(Self.idB.uuidString, in: h).isEmpty)
        let before = try #require(try await h.kit.getTunnel(in: h.handle, id: tunnelID))

        let result = try await call("moot_review_tunnel", [
            "tunnel_id": .string(tunnelID),
            "decision": .string("endorse"),
        ], in: h)

        #expect(isError(result), "an endpoint that names no memory must refuse the review; got: \(result)")
        #expect(errorCode(result) == "mutation_unavailable", "got: \(String(describing: errorCode(result)))")
        let after = try #require(try await h.kit.getTunnel(in: h.handle, id: tunnelID))
        #expect(after == before, "the refused review must leave the tunnel unchanged")
    }
}
