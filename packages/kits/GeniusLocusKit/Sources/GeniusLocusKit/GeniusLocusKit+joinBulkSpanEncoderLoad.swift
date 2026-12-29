import CorpusKit
import Foundation

extension GeniusLocusKit {
    func joinBulkSpanEncoderLoad(
        _ task: Task<BulkSpanEncoderLoad, Never>, for handle: EstateHandle
    ) async -> (any SpanEncoder)? {
        let openGeneration = derivedRebuildGenerations[handle]
        guard case .finished(let result) = await BulkEncoderWait.outcome(of: task),
              isSameOpen(handle, openGeneration), spanEncoderLaneDeadCause(for: handle) == nil else { return nil }
        guard case .loading(let current, let failures, let startedAt) = bulkSpanEncoders[handle], current == task else {
            if case .loaded(let encoder) = result { return encoder }
            return nil
        }
        switch result {
        case .loaded(let encoder):
            bulkSpanEncoders[handle] = .loaded(encoder)
            return encoder
        case .failed:
            let count = failures + 1
            bulkSpanEncoders[handle] = .failed(
                failures: count,
                retryAt: startedAt.addingTimeInterval(crossEncoderTimings.retryWaitSeconds(afterFailures: count)))
            return nil
        case .withdrawn:
            return nil
        }
    }
}
