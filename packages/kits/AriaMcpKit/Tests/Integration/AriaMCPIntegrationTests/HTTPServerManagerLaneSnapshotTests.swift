// Integration tests: each test builds a real GeniusLocusKit/LocusKit/PersistenceKit in-memory estate (create or
// provision, open, capture) before it builds the HTTP snapshot (r1 also the route projection) (rule 11), so it
// runs in the integration group. The rest of the suite's unit tests stay in
// Tests/AriaMCPTests/HTTPServerManagerLaneSurfacesTests.swift.

import AriaMCPTestSupport
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

@Suite("HTTP server manager lane snapshots")
struct HTTPServerManagerLaneSnapshotTests {
    @Test func r1SnapshotsMatchRoutes() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "manager-lane-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        for (content, code) in [("first", "004"), ("second", "005")] {
            let frame = CaptureFrame(content: content, channel: .typed, room: "manager-lane",
                latticeAnchor: LatticeAnchor(udcCode: code), addedBy: "test", embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        let dispatcher = ARIA_MCPDispatcher(info: .init(name: "ARIA_MCP", version: "test"), tooling: tooling)
        let lattice = await HTTPServer.latticeSnapshot(kit: kit, estate: handle)
        let latticeRoute = await HTTPServer.route(HTTPRequest(method: "GET", path: "/api/lattice", query: "", headers: ["host": "127.0.0.1"], body: Data()), dispatcher: dispatcher)
        #expect(lattice.status == 200)
        #expect(lattice.status == latticeRoute.status)
        #expect(lattice.body == latticeRoute.body)
        #expect(try JSONValue.parse(lattice.body) == JSONValue.parse(Data(#"{"addresses":[{"code":"004","count":1},{"code":"005","count":1}]}"#.utf8)))
        let admin = await HTTPServer.adminEstatesSnapshot(kit: kit, defaultEstate: handle, registeredEstates: [], estateHosts: [])
        let adminRoute = await HTTPServer.route(HTTPRequest(method: "GET", path: "/api/admin/estates", query: "", headers: ["host": "127.0.0.1"], body: Data()), dispatcher: dispatcher)
        #expect(admin.status == 200)
        #expect(admin.status == adminRoute.status)
        #expect(admin.body == adminRoute.body)
        let hosted = await HTTPServer.hostedEstatesListing(kit: kit, defaultEstate: handle, registeredEstates: [], estateHosts: [])
        #expect(hosted == (try JSONValue.parse(adminRoute.body)))
    }

    /// Pins the exact bytes both builders serve, over 20 encodes.
    /// - The admin half proves the builder's output is sorted: `ARIAAdminEstateEntry`
    ///   declares `estateUUID` before `backend`, so unsorted output cannot equal the
    ///   sorted vector body.
    /// - The lattice half pins the served bytes only. It does not prove sorting,
    ///   because `ARIALatticePayload` and `ARIALatticeAddress` declare `addresses`,
    ///   `code`, `count` in that order, which is already alphabetical.
    /// - The sort itself is proven by `SortedJSONTests`.
    @Test func r2SnapshotBytesArePinnedAndAdminIsSorted() async throws {
        let vector = try ReadSnapshotVector.load()
        let owner = OwnerCredentials(ownerIdentifier: "manager-lane-tests")

        let adminKit = GeniusLocusKit()
        let adminStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: adminStorage)
        guard case .new(let newDatabase) = state else { throw SnapshotNotANewEstateDatabase(state: state) }
        let params = EstateProvisionParams(
            estateName: vector.adminEstates.estateName, kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let adminHandle = try await adminKit.provision(
            newDatabase: newDatabase, storage: adminStorage, owner: owner, params: params, embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        let expectedAdmin = Data(vector.adminEstates.body.replacingOccurrences(
            of: vector.adminEstates.estateUUIDPlaceholder, with: adminHandle.estateUUID.uuidString).utf8)

        let latticeKit = GeniusLocusKit()
        let latticeStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: latticeStorage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let latticeHandle = try await latticeKit.open(
            storage: latticeStorage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        for (index, code) in vector.lattice.udcCodes.enumerated() {
            let frame = CaptureFrame(content: "vector drawer \(index)", channel: .typed, room: "snapshot-vector",
                latticeAnchor: LatticeAnchor(udcCode: code), addedBy: "test", embeddingModelID: "test-model-v1")
            _ = try await latticeKit.capture(latticeHandle, frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        let expectedLattice = Data(vector.lattice.body.utf8)
        for _ in 0..<20 {
            let lattice = await HTTPServer.latticeSnapshot(kit: latticeKit, estate: latticeHandle)
            #expect(lattice.body == expectedLattice)
            let admin = await HTTPServer.adminEstatesSnapshot(
                kit: adminKit, defaultEstate: adminHandle, registeredEstates: [], estateHosts: [])
            #expect(admin.body == expectedAdmin)
        }
        try await latticeKit.close(latticeHandle)
        try await adminKit.close(adminHandle)
    }
}
