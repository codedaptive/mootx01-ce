// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneReviewCenterIntegrationTests {
    private let session = "abcdef12-1234-5678-9abc-def012345678"
    private let offer = #"{"outcome":"session","session":{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"morning","generatedAt":"2026-01-02T03:04:05Z","sourceEstateState":"ready","sections":[],"actions":[{"id":"11111111-1111-1111-1111-111111111111","expectedEffect":"Keep","isReversible":true,"reversalAvailable":true}],"duplicateGroups":[{"id":"22222222-2222-2222-2222-222222222222","reason":"Duplicate","recordIDs":[],"choices":[{"id":"33333333-3333-3333-3333-333333333333","description":"Keep"}]},{"id":"44444444-4444-4444-4444-444444444444","reason":"Duplicate","recordIDs":[],"choices":[{"id":"55555555-5555-5555-5555-555555555555","description":"Other"}]}],"completionStatus":{"state":"notStarted"}}}"#
    private let routes = [("GET", "/api/lane/review"), ("GET", "/api/lane/review/session?kind=morning"), ("POST", "/api/lane/review/apply"), ("POST", "/api/lane/review/reverse"), ("POST", "/api/lane/review/resolve-duplicate"), ("POST", "/api/lane/review/complete")]

    @Test func routesRequireTokenAndRejectForeignOrigin() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            let missing = try await loopbackHTTP(port: api.boundPort(), method: method, path: path)
            #expect(missing.status == 401)
            let foreign = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)", "Origin":"https://evil.example"])
            #expect(foreign.status == 403)
        }
        #expect(await transport.recorded().isEmpty)
    }
    @Test func exactToolCallsAndEnvelopeReplies() async throws {
        let cases: [(String, String, String, String, NSDictionary, NSDictionary)] = [
            ("GET", "/api/lane/review", "moot_community_review_dashboard", "", [:], ["modes":[]]),
            ("GET", "/api/lane/review/session?kind=morning", "moot_community_review_session", "", ["kind":"morning"], ["outcome":"blocked", "reason":"daemon-blocked"]),
            ("POST", "/api/lane/review/apply", "moot_community_review_apply", #"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["actionID":"11111111-1111-1111-1111-111111111111", "sessionID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"apply", "actionId":"11111111-1111-1111-1111-111111111111", "sessionId":"abcdef12-1234-5678-9abc-def012345678"]),
            ("POST", "/api/lane/review/reverse", "moot_community_review_reverse", #"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["actionID":"11111111-1111-1111-1111-111111111111", "sessionID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"reverse", "actionId":"11111111-1111-1111-1111-111111111111", "sessionId":"abcdef12-1234-5678-9abc-def012345678"]),
            ("POST", "/api/lane/review/resolve-duplicate", "moot_community_review_resolve_duplicate", #"{"groupID":"22222222-2222-2222-2222-222222222222","choiceID":"33333333-3333-3333-3333-333333333333","sessionID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["groupID":"22222222-2222-2222-2222-222222222222", "choiceID":"33333333-3333-3333-3333-333333333333", "sessionID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"resolveDuplicate", "groupId":"22222222-2222-2222-2222-222222222222", "choiceId":"33333333-3333-3333-3333-333333333333", "sessionId":"abcdef12-1234-5678-9abc-def012345678"]),
            ("POST", "/api/lane/review/complete", "moot_community_review_complete", #"{"sessionID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["sessionID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"complete", "sessionId":"abcdef12-1234-5678-9abc-def012345678"])
        ]
        for (method, path, name, body, arguments, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            try await api.start()
            let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
            if method == "POST" {
                await transport.setAnswer(.communityResult(state: offer))
                let read = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
                #expect(read.status == 200)
            }
            let before = try await LaneEstateRouteTestSupport.calls(transport).count
            if path == "/api/lane/review" { await transport.setAnswer(.communityResult(state: #"{"modes":[]}"#)) }
            else if method == "GET" { await transport.setAnswer(.communityResult(state: #"{"outcome":"blocked","reason":"daemon-blocked"}"#)) }
            else { await transport.setAnswer(.communityResult(state: nil)) }
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: headers, body: Data(body.utf8))
            #expect(response.status == 200)
            #expect(try LaneEstateRouteTestSupport.object(response) == expected)
            let recorded = try await LaneEstateRouteTestSupport.calls(transport)
            #expect(recorded.count == before + 1)
            #expect(recorded.last?["params"] as? NSDictionary == ["name":name, "arguments":arguments] as NSDictionary)
            if method == "POST" {
                let again = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: headers, body: Data(body.utf8))
                #expect(again.status == 400)
                #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before + 1)
            }
            await api.stop()
        }
    }
    @Test func invalidKindBodiesAndUnofferedIDsNeverCallLane() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: offer))
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        let read = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(read.status == 200)
        let cases = [
            ("GET", "/api/lane/review/session", ""), ("GET", "/api/lane/review/session?kind=bad", ""),
            ("POST", "/api/lane/review/apply", #"{"actionID":"bad","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#),
            ("POST", "/api/lane/review/apply", #"{"actionID":"99999999-9999-9999-9999-999999999999","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#),
            ("POST", "/api/lane/review/apply", #"{"actionID":"11111111-1111-1111-1111-111111111111"}"#),
            ("POST", "/api/lane/review/apply", #"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678","extra":"x"}"#),
            ("POST", "/api/lane/review/complete", #"{"sessionID":"99999999-9999-9999-9999-999999999999"}"#),
            ("POST", "/api/lane/review/resolve-duplicate", #"{"groupID":"99999999-9999-9999-9999-999999999999","choiceID":"33333333-3333-3333-3333-333333333333","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#),
            ("POST", "/api/lane/review/resolve-duplicate", #"{"groupID":"22222222-2222-2222-2222-222222222222","choiceID":"99999999-9999-9999-9999-999999999999","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#),
            ("POST", "/api/lane/review/resolve-duplicate", #"{"groupID":"22222222-2222-2222-2222-222222222222","choiceID":"55555555-5555-5555-5555-555555555555","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#)
        ]
        for (method, path, body) in cases {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: headers, body: Data(body.utf8))
            #expect(response.status == 400)
            #expect(try LaneEstateRouteTestSupport.object(response) == ["error":"invalid_request"] as NSDictionary)
        }
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 1)
    }
    @Test func failuresAndWrongMethods() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        for (method, path) in routes {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method == "GET" ? "POST" : "GET", path: path, headers: headers)
            #expect(response.status == 405)
        }
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
        await transport.setAnswer(.toolRefusal(code: "denied", message: "private"))
        let refusal = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review", headers: headers)
        #expect(refusal.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(refusal) == ["error":"tool_refused", "refusal":"denied"] as NSDictionary)
        await transport.setAnswer(.rpcError(code: -32602))
        let rpc = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review", headers: headers)
        #expect(rpc.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(rpc) == ["error":"rpc_error"] as NSDictionary)
        await transport.setAnswer(.communityResult(state: #"{"modes":7}"#))
        let unreadable = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review", headers: headers)
        #expect(unreadable.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(unreadable) == ["error":"bad_response"] as NSDictionary)
    }
    @Test func mismatchedSessionKindDoesNotRecordOffer() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: #"{"outcome":"session","session":{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"weekly","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[{"id":"11111111-1111-1111-1111-111111111111","expectedEffect":"Keep","isReversible":true,"reversalAvailable":true}],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}}"#))
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        let read = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(read.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(read) == ["error":"bad_response"] as NSDictionary)
        let write = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: Data(#"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#.utf8))
        #expect(write.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(write) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 1)
    }

    @Test func riderUnreadableSessionClearsEarlierOffer() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = LaneEstateRouteTestSupport.headers
        await transport.setAnswer(.communityResult(state: offer))
        let first = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(first.status == 200)
        await transport.setAnswer(.toolRefusal(code: "denied", message: "private"))
        let refused = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(refused.status == 502)
        await transport.setAnswer(.communityResult(state: nil))
        let write = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: Data(#"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#.utf8))
        #expect(write.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(write) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 2)
    }

    @Test func blockedSessionRemovesEarlierOfferForItsKind() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: offer))
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        let first = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(first.status == 200)
        await transport.setAnswer(.communityResult(state: #"{"outcome":"blocked","reason":"daemon-blocked"}"#))
        let blocked = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(blocked.status == 200)
        let write = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: Data(#"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#.utf8))
        #expect(write.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(write) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 2)
    }

    @Test func acceptedWriteClearsOtherKindsOffers() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: offer))
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        let morning = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(morning.status == 200)
        await transport.setAnswer(.communityResult(state: #"{"outcome":"session","session":{"id":"aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa","kind":"weekly","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[{"id":"bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb","expectedEffect":"Keep","isReversible":true,"reversalAvailable":true}],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}}"#))
        let weekly = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=weekly", headers: headers)
        #expect(weekly.status == 200)
        await transport.setAnswer(.communityResult(state: nil))
        let first = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: Data(#"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#.utf8))
        #expect(first.status == 200)
        let second = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: Data(#"{"actionID":"bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb","sessionID":"aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"}"#.utf8))
        #expect(second.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(second) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 3)
    }

    @Test(arguments: [#"{"outcome":"blocked","reason":"daemon-blocked","skippedCount":-1}"#, #"{"outcome":"blocked","reason":"daemon-blocked","skippedCount":"3"}"#])
    func invalidSkippedCountIsBadResponse(_ state: String) async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: state))
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"])
        #expect(response.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(response) == ["error":"bad_response"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 1)
    }

    @Test func writeEndsSoNextReadOffers() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = LaneEstateRouteTestSupport.headers
        let path = "/api/lane/review/session?kind=morning"
        let body = Data(#"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#.utf8)
        await transport.setAnswer(.communityResult(state: offer))
        let firstRead = try await loopbackHTTP(port: api.boundPort(), path: path, headers: headers)
        #expect(firstRead.status == 200)
        await transport.setAnswer(.communityResult(state: nil))
        let firstWrite = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: body)
        #expect(firstWrite.status == 200)
        await transport.setAnswer(.communityResult(state: offer))
        let secondRead = try await loopbackHTTP(port: api.boundPort(), path: path, headers: headers)
        #expect(secondRead.status == 200)
        let before = try await LaneEstateRouteTestSupport.calls(transport).count
        await transport.setAnswer(.communityResult(state: nil))
        let secondWrite = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: body)
        #expect(secondWrite.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before + 1)
    }

    @Test func readOverlappingWriteRecordsNothing() async throws {
        let transport = LaneRouteSeamTransport()
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        var parked = await transport.parked.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = LaneEstateRouteTestSupport.headers
        let path = "/api/lane/review/session?kind=morning"
        let body = Data(#"{"actionID":"11111111-1111-1111-1111-111111111111","sessionID":"abcdef12-1234-5678-9abc-def012345678"}"#.utf8)
        await transport.setAnswer(.communityResult(state: offer))
        let first = try await loopbackHTTP(port: api.boundPort(), path: path, headers: headers)
        #expect(first.status == 200)
        _ = await verbs.next()
        await transport.setAnswer(.communityResult(state: nil))
        await transport.holdNextToolCall()
        let write = Task { try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: body) }
        _ = await parked.next()
        _ = await verbs.next()
        await transport.setAnswer(.communityResult(state: offer))
        await transport.holdNextToolCall()
        let read = Task { try await loopbackHTTP(port: api.boundPort(), path: path, headers: headers) }
        _ = await verbs.next()
        await transport.releaseHeldCall()
        _ = await parked.next()
        #expect(try await write.value.status == 200)
        await transport.releaseHeldCall()
        #expect(try await read.value.status == 200)
        let before = try await LaneEstateRouteTestSupport.calls(transport).count
        let denied = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: body)
        #expect(denied.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(denied) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before)
        let fresh = try await loopbackHTTP(port: api.boundPort(), path: path, headers: headers)
        #expect(fresh.status == 200)
        await transport.setAnswer(.communityResult(state: nil))
        let accepted = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/review/apply", headers: headers, body: body)
        #expect(accepted.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before + 2)
    }

    @Test func dashboardFiltersReasonAndSessionReportsSpecCount() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        await transport.setAnswer(.communityResult(state: #"{"modes":[{"kind":"morning","status":"blocked","reason":"Secret drawer text"}]}"#))
        let dashboard = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review", headers: headers)
        #expect(dashboard.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(dashboard) == ["modes":[["kind":"morning", "status":"blocked", "reason":"unknown"]]] as NSDictionary)
        // SPEC §17.2 fixture: a session reply with skippedCount.
        await transport.setAnswer(.communityResult(state: #"{"outcome":"session","skippedCount":3,"session":{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"morning","generatedAt":"2026-01-02T03:04:05Z","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}}"#))
        let response = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/review/session?kind=morning", headers: headers)
        #expect(response.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(response)["skippedCount"] as? Int == 3)
    }
}
