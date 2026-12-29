import CorpusKit

enum BulkSpanEncoderLoad: Sendable {
    case loaded(any SpanEncoder)
    case failed
    case withdrawn
}
