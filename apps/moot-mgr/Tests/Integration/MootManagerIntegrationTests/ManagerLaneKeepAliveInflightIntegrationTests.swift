import Foundation
import Testing
@testable import MootManager

@Suite struct ManagerLaneKeepAliveInflightIntegrationTests {
    @Test func inflightStopSurvivesUserRearm() async {
        let transport = ManagerLaneKeepAliveInflightTransport(.automaticRefused)
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let client = ManagerLaneClient(portReader: { 12345 }, transport: transport,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) }, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        await transport.expire()
        let (checks, checkDone) = AsyncStream<Void>.makeStream()
        let (sleeps, sleepArrived) = AsyncStream<Void>.makeStream()
        let (releases, releaseSleep) = AsyncStream<Void>.makeStream()
        let loop = ManagerLaneKeepAlive(check: {
            let result = await client.check()
            checkDone.yield(())
            return result
        }, sleep: { _ in
            sleepArrived.yield(())
            for await _ in releases { return }
            throw CancellationError()
        })
        var parked = await transport.parked.makeAsyncIterator()
        var finished = checks.makeAsyncIterator()
        var waiting = sleeps.makeAsyncIterator()
        await loop.start()
        _ = await parked.next()
        _ = await verbs.next()
        let user = Task {
            await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/status", body: Data(), client: client, keepAlive: loop)
        }
        _ = await verbs.next()
        await transport.release()
        _ = await user.value
        _ = await waiting.next()
        let count = await transport.recorded().count
        releaseSleep.yield(())
        _ = await finished.next()
        _ = await finished.next()
        let requests = await transport.recorded()
        #expect(requests.dropFirst(count).isEmpty)
        #expect(requests.dropFirst(3).filter { $0.path == "/manager/auth/finish" }.count == 1)
        await loop.stop()
    }

    @Test func queuedAutomaticCheckSendsNothingAfterRefusedUserFinish() async {
        let transport = ManagerLaneKeepAliveInflightTransport(.queuedAutomatic)
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let client = ManagerLaneClient(portReader: { 12345 }, transport: transport,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) }, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        var parked = await transport.parked.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        let connectRequestCount = await transport.recorded().count
        let loop = ManagerLaneKeepAlive(check: { await client.check() })
        let user = Task {
            await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/connect", body: Data(#"{"password":"password"}"#.utf8), client: client, keepAlive: loop)
        }
        _ = await verbs.next()
        _ = await parked.next()
        let automatic = Task { await loop.tick() }
        _ = await verbs.next()
        await transport.release()
        _ = await user.value
        #expect(await automatic.value == .stop)
        #expect(await transport.recorded().dropFirst(connectRequestCount).map(\.path) == [
            "/manager/auth/start", "/manager/auth/finish"
        ])
        #expect(await loop.latest().automatic == false)
    }

    @Test func noAutomaticFinishAfterRefusedUserFinish() async throws {
        let transport = ManagerLaneKeepAliveInflightTransport(.userRefused)
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let client = ManagerLaneClient(portReader: { 12345 }, transport: transport,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) }, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        await transport.expire()
        let (checks, checkDone) = AsyncStream<Void>.makeStream()
        let (never, neverRelease) = AsyncStream<Void>.makeStream()
        let loop = ManagerLaneKeepAlive(check: {
            let result = await client.check()
            checkDone.yield(())
            return result
        }, sleep: { _ in
            for await _ in never { return }
            throw CancellationError()
        })
        var parked = await transport.parked.makeAsyncIterator()
        var finished = checks.makeAsyncIterator()
        await loop.start()
        _ = await parked.next()
        _ = await verbs.next()
        let user = Task {
            await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/connect", body: Data(#"{"password":"password"}"#.utf8), client: client, keepAlive: loop)
        }
        _ = await verbs.next()
        await transport.release()
        _ = await user.value
        _ = await finished.next()
        _ = await loop.tick()
        let requests = await transport.recorded()
        let refused = try #require(requests.firstIndex { request in
            guard request.path == "/manager/auth/finish",
                  let object = try? JSONSerialization.jsonObject(with: request.body) as? [String: String] else { return false }
            return object["exchange"] == "exchange-3"
        })
        #expect(requests.dropFirst(refused + 1).filter { $0.path == "/manager/auth/finish" }.isEmpty)
        #expect(await loop.latest().automatic == false)
        await loop.stop()
        neverRelease.finish()
    }
}
