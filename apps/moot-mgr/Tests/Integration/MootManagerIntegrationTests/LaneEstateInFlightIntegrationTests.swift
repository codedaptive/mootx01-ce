import Foundation
import Testing
@testable import MootManager

@Suite struct LaneEstateInFlightIntegrationTests {
    @Test func writeEndsSoNextReadOffers() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = LaneEstateRouteTestSupport.headers
        let body = Data(#"{"choiceID":"restore-last-good"}"#.utf8)
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        let firstRead = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(firstRead.status == 200)
        await transport.setAnswer(.communityResult(state: nil))
        let firstWrite = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/recover", headers: headers, body: body)
        #expect(firstWrite.status == 200)
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        let secondRead = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(secondRead.status == 200)
        let before = try await LaneEstateRouteTestSupport.calls(transport).count
        await transport.setAnswer(.communityResult(state: nil))
        let secondWrite = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/recover", headers: headers, body: body)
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
        let body = Data(#"{"choiceID":"restore-last-good"}"#.utf8)
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        let first = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(first.status == 200)
        _ = await verbs.next()
        await transport.setAnswer(.communityResult(state: nil))
        await transport.holdNextToolCall()
        let write = Task { try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/recover", headers: headers, body: body) }
        _ = await parked.next()
        _ = await verbs.next()
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.missing))
        await transport.holdNextToolCall()
        let read = Task { try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers) }
        _ = await verbs.next()
        await transport.releaseHeldCall()
        _ = await parked.next()
        #expect(try await write.value.status == 200)
        await transport.releaseHeldCall()
        #expect(try await read.value.status == 200)
        let before = try await LaneEstateRouteTestSupport.calls(transport).count
        let denied = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/recover", headers: headers, body: body)
        #expect(denied.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(denied) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before)
        let fresh = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(fresh.status == 200)
        await transport.setAnswer(.communityResult(state: nil))
        let accepted = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/recover", headers: headers, body: body)
        #expect(accepted.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before + 2)
    }
}
