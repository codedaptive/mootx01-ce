// FactHalf.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

/// Which half of a fact produced a score.
public enum FactHalf: String, Sendable, Equatable, Codable {
    /// `vector_index` 0: the fact's subject.
    case subject
    /// `vector_index` 1: the fact's predicate and object.
    case body

    /// The half stored at `index`, or nil for any other index.
    init?(vectorIndex index: UInt32) {
        switch index {
        case 0: self = .subject
        case 1: self = .body
        default: return nil
        }
    }
}
