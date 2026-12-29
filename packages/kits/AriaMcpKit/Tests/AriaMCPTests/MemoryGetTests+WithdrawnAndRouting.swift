// MemoryGetTests+WithdrawnAndRouting.swift: withdrawn rows are refused, the gate
// matches moot_memory_search, and estate_id routes like moot_memory_search.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryGetTests {

    @Test func withdrawnDrawerIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-withdrawn")
        let handle = try await openEstate(in: kit, owner: owner)
        let drawer = try await seed("will be withdrawn", in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // moot_withdraw_memory takes memory_id.
        let withdrawResult = try await dispatcher.dispatch(
            name: "moot_withdraw_memory",
            arguments: .object(["memory_id": .string(drawer.id), "reason": .string("test")])
        )
        #expect(!isError(withdrawResult), "withdraw must succeed; got: \(withdrawResult)")

        // Withdrawn (usedToBelieve cluster) fails the currentlyBelieve default
        // gate — same posture moot_memory_search applies. v2 returns refusal.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: drawer.id))
        #expect(isError(result),
            "withdrawn drawer must be refused by memory-get; got: \(result)")
        // Guard, not fail-first: pins the refusal code a withdrawn row shares with an absent id.
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?
            .objectValue?["code"] == .string("memory_not_found"))
    }

    @Test func foundGateMatchesSearchDefaultExactly() async throws {
        // Cross-check: whatever moot_memory_search's default gate admits, so
        // must moot_memory_get — same drawer, same estate, both tools.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-parity")
        let handle = try await openEstate(in: kit, owner: owner)
        let visible = try await seed("visible to both tools", in: handle, kit: kit)
        let hidden = try await seed(
            "hidden from both tools", sensitivity: .restricted, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let searchResult = try await dispatcher.dispatch(
            name: "moot_memory_search", arguments: .object(["query": .string("both tools")]))
        // v2 search compact text: "found N candidate memories" (no ids).
        // Ids are in structuredContent.data.memories[].memory_id (lowercase).
        // Use the string representation to check structured data.
        let searchStr = "\(searchResult)".lowercased()
        #expect(searchStr.contains(visible.id.lowercased()),
            "visible drawer must appear in search structuredContent")
        #expect(!searchStr.contains(hidden.id.lowercased()),
            "restricted drawer must not appear in search results")

        // memory_get must agree with search's gate decision.
        let getVisible = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: visible.id))
        #expect(!isError(getVisible), "visible drawer must be returned by memory_get")

        let getHidden = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: hidden.id))
        #expect(isError(getHidden),
            "restricted drawer must be refused by memory_get; got: \(getHidden)")
    }

    // MARK: - 4. estateID routing (same gate moot_memory_search honors)

    @Test func omittedEstateIDHitsDefaultEstate() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-routing-default")
        let hA = try await openEstate(in: kit, owner: owner)   // default
        let hB = try await openEstate(in: kit, owner: owner)
        let drawer = try await seed("row-in-default", in: hA, kit: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: hA).registering(hB)

        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: drawer.id))
        #expect(!isError(result), "omitted estate_id must route to the default estate")
    }

    @Test func explicitDefaultEstateIDIsAccepted() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-routing-explicit")
        let hA = try await openEstate(in: kit, owner: owner)   // default
        let drawer = try await seed("row-in-A", in: hA, kit: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: hA)

        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: drawer.id, estateID: hA.estateUUID))
        #expect(!isError(result), "the default estate's own UUID must be accepted")
    }

    @Test func memoryGetNonDefaultEstateIdIsRefused() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-routing-refused")
        let hA = try await openEstate(in: kit, owner: owner)   // default
        let hB = try await openEstate(in: kit, owner: owner)
        let drawerInB = try await seed("row-in-B", in: hB, kit: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: hA).registering(hB)

        let server = ARIA_MCPDispatcher(
            info: .init(name: "memory-get-tests", version: "test"), tooling: dispatcher)
        let response = try #require(await server.handle(JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: .object([
                "name": .string("moot_memory_get"),
                "arguments": getArgs(id: drawerInB.id, estateID: hB.estateUUID),
            ]))))
        guard case .result(let result) = response.payload else {
            Issue.record("foreign estate must be a tool refusal, not a JSON-RPC error")
            return
        }
        #expect(result.objectValue?["isError"]?.boolValue == true)
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"]?.stringValue == "invalid_argument")
        #expect(error["message"]?.stringValue == "The requested estate is not available to this caller.")
        #expect(error["retryable"]?.boolValue == false)
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
            == "The requested estate is not available to this caller.")
        let searchResponse = try #require(await server.handle(JSONRPCRequest(
            id: .integer(2), method: "tools/call",
            params: .object([
                "name": .string("moot_memory_search"),
                "arguments": .object([
                    "query": .string("foreign estate"), "estate_id": .string(hB.estateUUID.uuidString),
                ]),
            ]))))
        guard case .result(let search) = searchResponse.payload else {
            Issue.record("foreign-estate search must be a tool refusal")
            return
        }
        #expect(search.objectValue?["isError"]?.boolValue == true)
        #expect(search.objectValue?["structuredContent"]?.objectValue?["error"]
            == result.objectValue?["structuredContent"]?.objectValue?["error"])
        #expect(search.objectValue?["content"]?.arrayValue?.first
            == result.objectValue?["content"]?.arrayValue?.first)
    }
}
