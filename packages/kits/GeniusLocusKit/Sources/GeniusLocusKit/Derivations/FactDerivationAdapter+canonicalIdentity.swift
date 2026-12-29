import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    static func canonicalIdentity(_ value: CanonicalFactValue) throws -> String {
        DerivationIdentity.rawDigest(try DerivationIdentity.canonicalData(value))
    }
}
