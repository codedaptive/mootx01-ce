import Foundation
import Testing
@testable import MootManager

@Suite struct ManagerLaneKeepAliveUserVerbIntegrationTests {
    @Test(arguments: [
        ("/api/control/lane/connect", ManagerLaneKeepAliveTransport.Mode.finishThrottle, ManagerLaneOutcome.failed(.throttled(retryAfterSeconds: 1))),
        ("/api/control/lane/connect", .malformedFinish, .failed(.badResponse)),
        ("/api/control/lane/status", .finishThrottle, .failed(.throttled(retryAfterSeconds: 1))),
        ("/api/control/lane/status", .malformedFinish, .failed(.badResponse))
    ])
    func unverifiedUserFinishStopsWithoutRelaunch(
        example: (String, ManagerLaneKeepAliveTransport.Mode, ManagerLaneOutcome)
    ) async {
        await exerciseUserFinish(path: example.0, mode: example.1, expected: example.2, rearm: false)
    }

    @Test func laterUserStatusRearmsAfterUnverifiedUserFinish() async {
        await exerciseUserFinish(
            path: "/api/control/lane/status", mode: .finishThrottle,
            expected: .failed(.throttled(retryAfterSeconds: 1)), rearm: true
        )
    }

    private func exerciseUserFinish(
        path: String, mode: ManagerLaneKeepAliveTransport.Mode, expected: ManagerLaneOutcome, rearm: Bool
    ) async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        #expect(await client.connect(password: "password") == .connected)
        let (stamps, stamp) = AsyncStream<Void>.makeStream()
        let loop = ManagerLaneKeepAlive(
            check: { await client.check() },
            sleep: { _ in try await Task.sleep(for: .seconds(86_400)) },
            clock: { stamp.yield(()); return Date(timeIntervalSince1970: 0) }
        )
        var events = stamps.makeAsyncIterator()
        await loop.start()
        _ = await events.next()
        #expect(await loop.latest().outcome == .connected)
        #expect(await loop.loopLaunches == 1)
        await transport.expire()
        let before = await transport.count()
        await transport.setMode(mode)
        let body = path.hasSuffix("connect") ? Data(#"{"password":"password"}"#.utf8) : Data()
        _ = await HTTPReadAPI.applyLaneControl(path: path, body: body, client: client, keepAlive: loop)
        let requests = await transport.recorded().dropFirst(before)
        #expect(requests.filter { $0.path == "/manager/auth/finish" }.count == 1)
        #expect(await loop.latest().outcome == expected)
        #expect(await loop.latest().automatic == false)
        #expect(await loop.loopLaunches == 1)
        if rearm {
            await transport.setMode(.success)
            _ = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/status", body: Data(), client: client, keepAlive: loop)
            #expect(await loop.latest().outcome == .connected)
            #expect(await loop.latest().automatic == true)
            #expect(await loop.loopLaunches == 2)
        }
        await loop.stop()
    }
}
