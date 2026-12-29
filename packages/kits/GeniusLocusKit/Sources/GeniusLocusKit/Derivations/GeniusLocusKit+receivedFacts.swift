import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// The facts and canonical values of a fact result's artifact, decoded
    /// through `ReceivedJSON`, so an artifact that names a key twice throws.
    /// `JSONDecoder`'s default date decoding reads `filedAt` as reference-date
    /// seconds, the wire form `FactDerivationAdapter.factArtifactData` writes.
    nonisolated static func receivedFacts(_ artifacts: [String: Data]) throws
        -> (facts: [KGFact], canonical: [String: CanonicalFactValue]) {
        if let bytes = artifacts["facts-v1"] { return (try ReceivedJSON.decode([KGFact].self, from: bytes), [:]) }
        if let bytes = artifacts["canonical-facts-v1"] {
            let payload = try ReceivedJSON.decode(ReceivedCanonicalFacts.self, from: bytes)
            return (payload.facts, payload.canonicalValues)
        }
        return ([], [:])
    }
}
