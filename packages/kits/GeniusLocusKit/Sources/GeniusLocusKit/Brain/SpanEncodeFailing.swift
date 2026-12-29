struct SpanEncodeFailing: Sendable, Equatable {
    let count: Int
    let kind: SpanEncodeFailureKind

    init?(batch: SpanEncodeBatchResult) {
        guard batch.encoded == 0, batch.failed > 0, let kind = batch.firstFailure else { return nil }
        self.count = batch.failed
        self.kind = kind
    }

    var laneDetailSuffix: String { "; encode failing: \(count) (\(kind.rawValue))" }
}
