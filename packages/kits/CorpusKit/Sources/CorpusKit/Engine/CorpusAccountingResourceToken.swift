struct CorpusAccountingResourceToken: Sendable, Equatable {
    let modelID: String
    let accountingEpoch: Int64
    let revision: Int64
    let modelVersions: [CorpusAccountingVersionBinding]

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.modelID.utf8.elementsEqual(rhs.modelID.utf8)
            && lhs.accountingEpoch == rhs.accountingEpoch
            && lhs.revision == rhs.revision
            && lhs.modelVersions == rhs.modelVersions
    }
}
