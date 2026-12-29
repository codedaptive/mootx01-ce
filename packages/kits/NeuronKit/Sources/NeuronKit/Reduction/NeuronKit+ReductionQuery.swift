// NeuronKit+ReductionQuery.swift
//
// The query side the reduction signals of `NeuronKit.ReductionSignal` (ReductionSignals.swift) score against.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import SubstrateML

extension NeuronKit {
    /// The query side a signal scores against: the raw query text plus its
    /// optional lattice anchor (the region the query is "about"). When the query
    /// carries no anchor the `lattice` signal returns its neutral value.
    public struct ReductionQuery: Sendable, Equatable {
        /// The raw query text.
        public let text: String
        /// The query's UDC lattice code, or `""` when the query is unanchored.
        public let udcCode: String
        /// The query's Wikidata Q-ID, or `""` when the query carries none.
        /// Together with `udcCode` this is the query's §8.3 lattice anchor.
        public let qid: String

        /// Build a query context. `udcCode`/`qid` default to unanchored.
        public init(text: String, udcCode: String = "", qid: String = "") {
            self.text = text
            self.udcCode = udcCode
            self.qid = qid
        }
    }
}
