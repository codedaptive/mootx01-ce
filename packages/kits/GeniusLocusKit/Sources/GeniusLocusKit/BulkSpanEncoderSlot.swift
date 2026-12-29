import CorpusKit
import Foundation

enum BulkSpanEncoderSlot: Sendable {
    case loading(Task<BulkSpanEncoderLoad, Never>, failures: Int, startedAt: Date)
    case loaded(any SpanEncoder)
    case failed(failures: Int, retryAt: Date)
}
