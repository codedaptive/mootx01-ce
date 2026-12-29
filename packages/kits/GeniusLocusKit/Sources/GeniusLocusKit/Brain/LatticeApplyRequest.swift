import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public struct LatticeApplyRequest: Sendable {
    public let resultID: String
    public let sourceID: String
    public let expectedSourceRevisionDigest: String
    public init(resultID: String, sourceID: String, expectedSourceRevisionDigest: String) {
        self.resultID = resultID; self.sourceID = sourceID
        self.expectedSourceRevisionDigest = expectedSourceRevisionDigest
    }
}
