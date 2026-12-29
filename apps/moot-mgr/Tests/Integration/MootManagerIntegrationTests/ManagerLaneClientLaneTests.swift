import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

private actor LatchRaceTransport: ManagerLaneTransport {
    let parked: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation
    private let underlying = ManagerLaneClientTokenTransport()
    private var gate: CheckedContinuation<Void, Never>?
    private var requests: [ManagerLaneHTTPRequest] = []
    private var starts = 0
    private var finishes = 0

    init() { (parked, signal) = AsyncStream.makeStream() }
    func expire() async { await underlying.expire() }
    func release() { gate?.resume(); gate = nil }
    func count() -> Int { requests.count }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        if request.path == "/manager/auth/start" {
            starts += 1
            if starts == 3 {
                return ManagerLaneHTTPResponse(status: 503, headers: [:], body: Data(#"{"error":"busy"}"#.utf8))
            }
        }
        if request.path == "/manager/auth/finish" {
            finishes += 1
            if finishes == 2 {
                await withCheckedContinuation { continuation in
                    gate = continuation
                    signal.yield(())
                }
                return ManagerLaneHTTPResponse(status: 429, headers: ["Retry-After": "1"], body: Data(#"{"error":"throttled"}"#.utf8))
            }
        }
        return try await underlying.send(request)
    }
}

@Suite struct ManagerLaneClientLatchTests {
    @Test func userVerbBegunBeforeFailureDoesNotRearm() async {
        let lane = LatchRaceTransport()
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let client = ManagerLaneClient(portReader: { 12345 }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) }, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        var parked = await lane.parked.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        await lane.expire()
        let automatic = Task { await client.check() }
        _ = await parked.next()
        _ = await verbs.next()
        let user = Task { await client.statusCheck() }
        _ = await verbs.next()
        await lane.release()
        #expect(await automatic.value == ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false))
        #expect(await user.value == ManagerLaneCheck(.failed(.busy(retryAfterSeconds: nil)), failedStep: .start, serverVerified: false))
        let count = await lane.count()
        #expect(await client.check() == ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false))
        #expect(await lane.count() == count)
    }
}
