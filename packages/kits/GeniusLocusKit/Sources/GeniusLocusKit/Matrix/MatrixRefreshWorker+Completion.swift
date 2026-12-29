import Foundation

extension MatrixRefreshWorker {
    package func wait() async throws -> MatrixTier {
        guard let task else {
            if let lastResult, let tier = try lastResult.get() { return tier }
            throw MatrixRecordError.corrupt(statusValue.reason ?? "matrix refresh has no result")
        }
        let pass = serial
        let result = await task.result
        guard !closed, pass == serial else { throw CancellationError() }
        // An explicit waiter retires the completed slot before its next request.
        // Its GLK caller installs the returned tier; background completion uses
        // the original publication closure.
        await finish(result, pass: pass, publish: { _ in })
        guard let tier = try result.get() else { throw MatrixRecordError.corrupt("training gate dormant; no refresh performed") }
        return tier
    }

    func finish(_ result: Result<MatrixTier?, Error>, pass: UInt64,
                        publish: @Sendable (MatrixTier) async -> Void) async {
        guard pass == serial, !closed, task != nil else { return }
        lastResult = result
        task = nil
        switch result {
        case .success(let tier):
            statusValue.phase = .idle
            if let tier { statusValue.watermark = tier.lastHLC; await publish(tier) }
            else { statusValue.reason = "training gate dormant; no refresh performed" }
        case .failure(let error):
            switch error {
            case MatrixRecordError.workingSetLimit, MatrixRecordError.sourceChanged, MatrixRecordError.publicationConflict:
                statusValue.phase = .deferred
            default: statusValue.phase = .failed
            }
            statusValue.reason = String(describing: error)
        }
    }

    /// A rebuild must distinguish a retired worker from genuine task cancellation.
    package func isClosed() -> Bool { closed }

    package func close() async {
        closed = true; serial &+= 1
        let running = task; task = nil
        running?.cancel()
        _ = await running?.result
    }
}
