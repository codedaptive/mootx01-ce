import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

/// True when the filter chain carries an `.inWing` predicate at any depth.
/// The unionBest lexical lane reads scope-first under a wing (see lane 2).
/// Whether the chain names an explicit scope the lexical lane should read
/// scope-first: a wing (`inWing`) or an identity set (`idIn`, spec B-11b).
/// Under either, the locus lane's admitted rows ARE the scope and the BM25
/// read ranks them (`bm25TopKBySource(query:limit:within:)`) instead of the
/// estate-wide top `lexicalDepth`.
func namesWingScope(_ chain: [LocusKit.Filter]) -> Bool {
    chain.contains { filter in
        switch filter {
        case .inWing, .idIn: return true
        case .all(let inner), .any(let inner): return namesWingScope(inner)
        default: return false
        }
    }
}
