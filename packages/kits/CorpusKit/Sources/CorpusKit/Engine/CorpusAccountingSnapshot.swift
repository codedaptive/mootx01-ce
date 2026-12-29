struct CorpusAccountingSnapshot: Sendable, Equatable {
    let estateEpoch: Int64
    let estateRevision: Int64
    let resources: [CorpusAccountingResourceToken]
}
