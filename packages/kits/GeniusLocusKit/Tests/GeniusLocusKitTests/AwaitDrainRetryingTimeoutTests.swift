import Testing
import CorpusKit
import QueueKit
@testable import GeniusLocusKit

@Suite struct AwaitDrainRetryingTimeoutTests {
    struct OtherError: Error, Equatable {}

    /// What one attempt does.
    enum Step: Sendable {
        case drained
        case corpusTimeout(pending: Int, inFlight: Int)
        case queueTimeout
        case other
    }

    /// How the whole wait ends.
    enum End: Equatable, Sendable {
        case returned
        case threwOther
        case threwCorpusTimeout(pending: Int, inFlight: Int)
    }

    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let budget: Duration?
        let steps: [Step]
        let end: End
        let attempts: Int
        var testDescription: String { name }
    }

    static let rows: [Row] = [
        Row(name: "timeout, timeout, drained", budget: nil,
            steps: [.corpusTimeout(pending: 1, inFlight: 0), .corpusTimeout(pending: 1, inFlight: 0), .drained],
            end: .returned, attempts: 3),
        Row(name: "other error first", budget: nil,
            steps: [.other, .drained],
            end: .threwOther, attempts: 1),
        Row(name: "timeout then other error", budget: nil,
            steps: [.corpusTimeout(pending: 1, inFlight: 0), .other, .drained],
            end: .threwOther, attempts: 2),
        Row(name: "queue timeout then drained", budget: nil,
            steps: [.queueTimeout, .drained],
            end: .returned, attempts: 2),
        // 30 s elapse per attempt: 30 s < 60 s retries, 60 s >= 60 s rethrows the second.
        Row(name: "budget spent", budget: .seconds(60),
            steps: [.corpusTimeout(pending: 7, inFlight: 1), .corpusTimeout(pending: 5, inFlight: 2),
                    .corpusTimeout(pending: 3, inFlight: 3), .drained],
            end: .threwCorpusTimeout(pending: 5, inFlight: 2), attempts: 2),
    ]

    @Test(arguments: rows)
    func retryRule(row: Row) async {
        var attempts = 0
        var windows: [Duration] = []
        let end: End
        do {
            try await awaitDrainRetryingTimeout(
                window: .seconds(30),
                budget: row.budget,
                elapsed: { .seconds(30 * attempts) },
                attempt: { window in
                    windows.append(window)
                    let step = row.steps[attempts]
                    attempts += 1
                    switch step {
                    case .drained: return
                    case .corpusTimeout(let pending, let inFlight):
                        throw CorpusKitError.drainTimeout(pending: pending, inFlight: inFlight)
                    case .queueTimeout: throw QueueError.drainTimeout(pending: 4, inFlight: 4)
                    case .other: throw OtherError()
                    }
                })
            end = .returned
        } catch CorpusKitError.drainTimeout(let pending, let inFlight) {
            end = .threwCorpusTimeout(pending: pending, inFlight: inFlight)
        } catch is OtherError {
            end = .threwOther
        } catch {
            Issue.record("unexpected error \(error)")
            return
        }
        #expect(end == row.end)
        #expect(attempts == row.attempts)
        #expect(windows.allSatisfy { $0 == .seconds(30) })
    }

    @Test func cancellationStopsRetry() async {
        let outcome = await Task {
            var attempts = 0
            do {
                try await awaitDrainRetryingTimeout(
                    window: .seconds(30),
                    budget: nil,
                    elapsed: { .zero },
                    attempt: { _ in
                        attempts += 1
                        withUnsafeCurrentTask { $0?.cancel() }
                        throw CorpusKitError.drainTimeout(pending: 1, inFlight: 0)
                    })
                return (attempts, "returned")
            } catch is CancellationError {
                return (attempts, "cancelled")
            } catch {
                return (attempts, "\(error)")
            }
        }.value
        #expect(outcome.0 == 1)
        #expect(outcome.1 == "cancelled")
    }
}
