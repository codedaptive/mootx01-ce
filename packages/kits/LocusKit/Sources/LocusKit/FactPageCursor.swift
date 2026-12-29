import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

struct FactPageCursor: Codable {
    let filterDigest: String
    let snapshotRevision: String
    let lastSourceID: String
    let lastFactID: String
}
