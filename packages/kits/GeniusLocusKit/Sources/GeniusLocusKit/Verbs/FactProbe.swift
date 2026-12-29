// FactProbe.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

// MARK: - Public value types

/// What `factsNearest` scores the facts against.
public enum FactProbe: Sendable, Equatable {
    /// Free text, encoded with the estate's span encoder (`encodeQuery`, the
    /// query prefix applies). With no encoder registered the read is empty.
    case text(String)
    /// A float vector in the active encoder's space, used as given (the
    /// caller normalises it if it wants a cosine).
    case vector([Float])
}
