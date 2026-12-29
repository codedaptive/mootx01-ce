import Foundation

struct CorpusAccountingVersionBinding: Sendable, Equatable {
    let modelVersion: String
    let codecIdentity: Data

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.modelVersion.utf8.elementsEqual(rhs.modelVersion.utf8)
            && lhs.codecIdentity == rhs.codecIdentity
    }
}
