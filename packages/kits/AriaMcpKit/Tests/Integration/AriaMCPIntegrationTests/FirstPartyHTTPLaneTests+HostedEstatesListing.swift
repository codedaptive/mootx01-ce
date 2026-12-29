// FirstPartyHTTPLaneTests: mootx01/host/hosted-estates lists the roster as GET
// /api/admin/estates does, and is a sealed internal error without a roster or kit.

import Testing
import Foundation
import GeniusLocusKit
import ServingLib
@testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Hosted estates on the authenticated lane: the listing

    @Test("hosted-estates lists the roster on the authenticated lane, default first, with the roster's duty states")
    func hostedEstatesListsRosterOnAuthenticatedLane() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-roster-default")
        let mount = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-roster-mount")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: defaultHandle), auth: auth,
            estateHosts: [
                EstateHostStatus(handle: defaultHandle, dutyState: { .running }),
                EstateHostStatus(handle: mount, dutyState: { .notStarted }),
            ],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body: hostedEstatesBody(id: 1))
        expectSealed(response, session: session, sequence: 1)
        let listing = try hostedListing(response)
        try #require(listing.hosted.count == 2,
                     "default plus rostered mount must list 2 entries; got \(listing.hosted.count)")

        #expect(listing.hosted[0].estateUUID == defaultHandle.estateUUID.uuidString)
        #expect(listing.hosted[1].estateUUID == mount.estateUUID.uuidString)
        #expect(listing.hosted[0].dutyState == "running")
        #expect(listing.hosted[1].dutyState == "notStarted")
        for row in listing.hosted {
            #expect(row.kind == "GLK")
            #expect(row.backend == "InMemory")
            #expect(row.mountState == "mounted")
        }
        #expect(listing.hosted[0].estateName == defaultHandle.estateName)
        #expect(listing.hosted[1].estateName == mount.estateName)
    }

    @Test("hosted-estates equals GET /api/admin/estates field for field on the same server")
    func hostedEstatesMatchesAdminEstatesFieldForField() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-match-default")
        let mount = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-match-mount")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: defaultHandle), auth: auth,
            estateHosts: [
                EstateHostStatus(handle: defaultHandle, dutyState: { .running }),
                EstateHostStatus(handle: mount, dutyState: { .notStarted }),
            ],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let hosted = authenticatedRequest(port: port, session: session, sequence: 1, body: hostedEstatesBody(id: 1))
        expectSealed(hosted, session: session, sequence: 1)

        let admin = adminEstatesReply(port: port)
        #expect(statusLine(admin).contains("200"))
        let adminText = try #require(admin?.components(separatedBy: "\r\n\r\n").last)
        let adminData = Data(adminText.utf8)
        let adminListing = try JSONDecoder().decode(HostedEstatesListing.self, from: adminData)
        let adminObject = try #require(try JSONSerialization.jsonObject(with: adminData) as? [String: Any])
        #expect(Set(adminObject.keys) == ["hosted"])
        let adminRows = try #require(adminObject["hosted"] as? [[String: Any]])

        let hostedObject = try resultObject(hosted)
        #expect(Set(hostedObject.keys) == ["hosted"])
        let hostedRows = try #require(hostedObject["hosted"] as? [[String: Any]])

        #expect(try hostedListing(hosted) == adminListing,
                "the first-party listing must equal GET /api/admin/estates field for field")
        try #require(adminRows.count == 2 && hostedRows.count == 2,
                     "both listings must carry the default and the mount; admin \(adminRows.count), first-party \(hostedRows.count)")
        let shapeKeys = try hostedEntryKeys()
        for (adminRow, hostedRow) in zip(adminRows, hostedRows) {
            #expect(Set(hostedRow.keys) == Set(adminRow.keys),
                    "entry keys must match the admin listing; got \(Set(hostedRow.keys).sorted())")
            #expect(Set(hostedRow.keys) == shapeKeys,
                    "entry keys must be exactly the shape fixture's entryKeys")
        }
    }

    @Test("hosted-estates without tooling reads its one estate through the kit that holds it")
    func hostedEstatesWithoutToolingReadsThroughTheKitThatHoldsTheEstate() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-no-tooling")
        let (auth, descriptor) = hostedAuth()
        // Community-only dispatcher: no ToolDispatcher, so the listing must come
        // from estateHosts[0] read through estateKit.
        let (port, stop) = try startServingFirstPartyHosted(
            makeProviderDispatcher(FirstPartyHTTPProvider()), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body: hostedEstatesBody(id: 1))
        expectSealed(response, session: session, sequence: 1)
        let listing = try hostedListing(response)
        try #require(listing.hosted.count == 1,
                     "the one rostered estate must be the one listing; got \(listing.hosted.count)")
        let row = listing.hosted[0]
        #expect(row.estateUUID == handle.estateUUID.uuidString)
        #expect(row.estateName == handle.estateName)
        #expect(row.kind == "GLK")
        // A kit that does not hold the estate reads it as "closed" for both
        // fields. These words hold only when the lookup goes through the kit
        // that opened the estate.
        #expect(row.backend == "InMemory", "backend must be read through the holding kit; got \(row.backend)")
        #expect(row.mountState == "mounted", "mountState must be read through the holding kit; got \(row.mountState)")
        #expect(row.dutyState == "running")
    }

    @Test("hosted-estates with neither tooling nor an estate kit is a sealed internal error, never a listing")
    func hostedEstatesWithoutToolingOrKitIsInternalError() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-no-kit")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            makeProviderDispatcher(FirstPartyHTTPProvider()), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: nil
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body: hostedEstatesBody(id: 1))
        expectSealed(response, session: session, sequence: 1)
        let error = try errorObject(response)
        #expect(error["code"] as? Int == JSONRPCErrorCode.internalError)
        #expect(error["message"] as? String == "Hosted estates unavailable")
        #expect(response?.contains("\"hosted\"") != true)
    }

    @Test("hosted-estates with an estate kit but no roster is a sealed internal error, never a listing")
    func hostedEstatesWithoutRosterIsInternalError() async throws {
        let kit = GeniusLocusKit()
        _ = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-no-roster")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            makeProviderDispatcher(FirstPartyHTTPProvider()), auth: auth,
            estateHosts: [],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body: hostedEstatesBody(id: 1))
        expectSealed(response, session: session, sequence: 1)
        let error = try errorObject(response)
        #expect(error["code"] as? Int == JSONRPCErrorCode.internalError)
        #expect(error["message"] as? String == "Hosted estates unavailable")
        #expect(response?.contains("\"hosted\"") != true)
    }
}
