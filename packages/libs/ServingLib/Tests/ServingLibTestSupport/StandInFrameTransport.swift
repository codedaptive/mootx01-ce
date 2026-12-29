import Foundation
import ServingLib

package actor StandInFrameTransport: ServingFrameTransport {
    package typealias Response = @Sendable (Data, URL) async throws -> ServingHTTPReply
    private let response: Response
    private let hold: Bool
    private var frames: [Data] = []
    private var completed = 0
    private var completedAtArrival: [Int] = []
    private var held: [CheckedContinuation<Void, Never>] = []
    private var arrivalWaiters: [(Int, CheckedContinuation<Void, Never>)] = []

    package init(hold: Bool = false, response: @escaping Response) {
        self.hold = hold
        self.response = response
    }

    package func post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply {
        frames.append(frame)
        completedAtArrival.append(completed)
        let ready = arrivalWaiters.filter { $0.0 <= frames.count }
        arrivalWaiters.removeAll { $0.0 <= frames.count }
        for (_, waiter) in ready { waiter.resume() }
        if hold {
            await withCheckedContinuation { held.append($0) }
        }
        defer { completed += 1 }
        return try await response(frame, endpoint)
    }

    package func waitForArrivals(_ count: Int) async {
        guard frames.count < count else { return }
        await withCheckedContinuation { arrivalWaiters.append((count, $0)) }
    }

    package func releaseOne() {
        guard !held.isEmpty else { return }
        held.removeFirst().resume()
    }

    package func releaseAll() {
        let pending = held
        held.removeAll()
        for continuation in pending { continuation.resume() }
    }

    package func postedFrames() -> [Data] { frames }
    package func completionCountsAtArrival() -> [Int] { completedAtArrival }
}
