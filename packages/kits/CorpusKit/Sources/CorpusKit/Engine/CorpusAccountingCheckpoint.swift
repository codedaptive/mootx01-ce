import Foundation

struct CorpusAccountingCheckpoint: Sendable, Equatable {
    let scopeKind: String
    let resourceID: String
    let bootstrapVersion: Int64
    let accountingEpoch: Int64
    let revision: Int64
    let lastAdmissionSequence: Int64
    let maintenanceState: String
    let modelVersions: [CorpusAccountingVersionBinding]
    let snapshot: CorpusAccountingSnapshot?
    let updatedAt: Date

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.scopeKind == rhs.scopeKind
            && lhs.resourceID.utf8.elementsEqual(rhs.resourceID.utf8)
            && lhs.bootstrapVersion == rhs.bootstrapVersion
            && lhs.accountingEpoch == rhs.accountingEpoch
            && lhs.revision == rhs.revision
            && lhs.lastAdmissionSequence == rhs.lastAdmissionSequence
            && lhs.maintenanceState == rhs.maintenanceState
            && lhs.modelVersions == rhs.modelVersions
            && lhs.snapshot == rhs.snapshot
            && lhs.updatedAt == rhs.updatedAt
    }
}
