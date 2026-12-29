import PersistenceKit

extension InvertedIndexStore {
    func reserve(bytes: Int) -> Bool {
        let granted = residentMemoryLedger.reserve(owner: ledgerOwner, key: Self.ledgerKey, bytes: bytes)
        if !granted, resident == nil { residency = .nonResident(.ledgerRefusal) }
        return granted
    }

    func reserveAside(_ counts: KeywordCorpusCounts) -> Bool {
        guard residency != .nonResident(.diskBacked) else { return false }
        let bytes = BM25ResidentIndex.footprint(postings: counts.postings, distinctTerms: counts.distinctTerms,
                                                documents: counts.documents)
        guard chargeAside(bytes) else { return false }
        asideToken &+= 1
        return true
    }

    private func chargeAside(_ bytes: Int) -> Bool {
        guard residentMemoryLedger.reserve(owner: ledgerOwner, key: Self.asideKey, bytes: bytes) else {
            if resident == nil { residency = .nonResident(.ledgerRefusal) }
            return false
        }
        asideBytes = bytes
        return true
    }

    func appendToAside(_ changes: [KeywordPostingsChange]) {
        guard let token = asideLog?.token, let asideBytes, !changes.isEmpty else { return }
        let postings = changes.reduce(0) { $0 + $1.termFrequencies.count }
        let terms = Set(changes.flatMap { $0.termFrequencies.keys })
        let growth = BM25ResidentIndex.footprint(postings: postings, distinctTerms: terms.count,
                                                  documents: changes.count)
        let (bytes, overflow) = asideBytes.addingReportingOverflow(growth)
        guard chargeAside(overflow ? Int.max : bytes) else {
            refusedToken = token
            closeAside(token: token)
            return
        }
        asideLog?.changes.append(contentsOf: changes)
    }
}
