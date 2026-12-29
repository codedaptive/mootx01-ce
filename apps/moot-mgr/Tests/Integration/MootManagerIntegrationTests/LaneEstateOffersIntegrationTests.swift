// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneEstateOffersIntegrationTests {
    private let planID = "ABCDEF12-1234-5678-9ABC-DEF012345678"
    private let otherID = "ABCDEF12-1234-5678-9ABC-DEF012345679"
    private let headers = LaneEstateRouteTestSupport.headers

    private func request(_ api: HTTPReadAPI, _ path: String, body: String? = nil) async throws -> LoopbackHTTPResponse {
        try await loopbackHTTP(port: api.boundPort(), method: body == nil ? "GET" : "POST", path: "/api/lane/estate" + path, headers: headers, body: Data((body ?? "").utf8))
    }

    private func assertNoCall(_ name: String, _ transport: LaneRouteSeamTransport) async throws {
        let recorded = try await LaneEstateRouteTestSupport.calls(transport)
        let matching = recorded.filter { ($0["params"] as? NSDictionary)?["name"] as? String == name }
        #expect(matching.isEmpty)
    }

    private func recoveryAfterCreate(_ answer: LaneRouteSeamTransport.Answer, createStatus: Int) async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        let inspect = try await request(api, "")
        #expect(inspect.status == 200)
        await transport.setAnswer(answer)
        let create = try await request(api, "/create", body: #"{"name":"Home"}"#)
        #expect(create.status == createStatus)
        let recover = try await request(api, "/recover", body: #"{"choiceID":"restore-last-good"}"#)
        #expect(recover.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(recover) == ["error":"invalid_request"] as NSDictionary)
        try await assertNoCall("moot_community_estate_recover", transport)
    }

    @Test func riderUnreadableInspectClearsEarlierChoice() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        let first = try await request(api, "")
        #expect(first.status == 200)
        await transport.setAnswer(.communityResult(state: #"{"state":"bogus"}"#))
        let unreadable = try await request(api, "")
        #expect(unreadable.status == 502)
        await transport.setAnswer(.communityResult(state: nil))
        let recover = try await request(api, "/recover", body: #"{"choiceID":"restore-last-good"}"#)
        #expect(recover.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(recover) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 2)
    }

    @Test func riderUnreadableInspectDuringWritePreservesWriteOffer() async throws {
        let transport = LaneRouteSeamTransport()
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        var parked = await transport.parked.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        try await api.start()
        defer { Task { await api.stop() } }
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        await transport.holdNextToolCall()
        let write = Task { try await request(api, "/create", body: #"{"name":"Home"}"#) }
        _ = await parked.next()
        _ = await verbs.next()
        await transport.setAnswer(.toolRefusal(code: "denied", message: "private"))
        await transport.holdNextToolCall()
        let read = Task { try await request(api, "") }
        _ = await verbs.next()
        await transport.releaseHeldCall()
        _ = await parked.next()
        #expect(try await write.value.status == 200)
        await transport.releaseHeldCall()
        #expect(try await read.value.status == 502)
        await transport.setAnswer(.communityResult(state: nil))
        let recover = try await request(api, "/recover", body: #"{"choiceID":"restore-last-good"}"#)
        #expect(recover.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 3)
    }

    @Test func envelopeOnlyWriteClearsRecoveryChoice() async throws {
        try await recoveryAfterCreate(.communityResult(state: nil), createStatus: 200)
    }

    @Test func undecodableWriteClearsRecoveryChoice() async throws {
        try await recoveryAfterCreate(.communityResult(state: #"{"state":"bogus"}"#), createStatus: 502)
    }

    @Test func refusedWriteClearsRecoveryChoice() async throws {
        try await recoveryAfterCreate(.toolRefusal(code: "denied", message: "private"), createStatus: 502)
    }

    @Test func migrateRequiresOfferedPlan() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let body = #"{"planID":"\#(planID)"}"#
        let before = try await request(api, "/migrate", body: body)
        #expect(before.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(before) == ["error":"invalid_request"] as NSDictionary)
        try await assertNoCall("moot_community_estate_migrate", transport)
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.plan(otherID)))
        let inspect = try await request(api, "")
        #expect(inspect.status == 200)
        let different = try await request(api, "/migrate", body: body)
        #expect(different.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(different) == ["error":"invalid_request"] as NSDictionary)
        try await assertNoCall("moot_community_estate_migrate", transport)
    }

    @Test func migrateSendsOfferedPlanLowercased() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.plan(planID)))
        let inspect = try await request(api, "")
        #expect(inspect.status == 200)
        await transport.setAnswer(.communityResult(state: #"{"state":"checking"}"#))
        let migrate = try await request(api, "/migrate", body: #"{"planID":"\#(planID)"}"#)
        #expect(migrate.status == 200)
        let calls = try await LaneEstateRouteTestSupport.calls(transport)
        #expect(calls.count == 2)
        #expect(calls.last?["params"] as? NSDictionary == ["name":"moot_community_estate_migrate", "arguments":["planID":"abcdef12-1234-5678-9abc-def012345678"]] as NSDictionary)
    }

    @Test func envelopeOnlyWriteClearsOfferedPlan() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.plan(planID)))
        let inspect = try await request(api, "")
        #expect(inspect.status == 200)
        await transport.setAnswer(.communityResult(state: nil))
        let create = try await request(api, "/create", body: #"{"name":"Home"}"#)
        #expect(create.status == 200)
        let migrate = try await request(api, "/migrate", body: #"{"planID":"\#(planID)"}"#)
        #expect(migrate.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(migrate) == ["error":"invalid_request"] as NSDictionary)
        try await assertNoCall("moot_community_estate_migrate", transport)
    }
}
