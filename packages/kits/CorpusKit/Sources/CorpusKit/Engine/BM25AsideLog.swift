struct BM25AsideLog: Sendable {
    let token: UInt64
    var changes: [KeywordPostingsChange]
}
