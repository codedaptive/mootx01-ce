// WikidataAdjacencyProvider.swift
//
// Part of lattice distance; the overview is in LatticeDistance.swift.

import Foundation
import SubstrateTypes

// MARK: - Wikidata graph distance

/// Adjacency over the subclass-of / instance-of / part-of edge
/// set. Production implementations consult Wikidata SPARQL or a
/// local dump; the reference accepts a callback.
public protocol WikidataAdjacencyProvider {
    /// Returns the set of Q-IDs reachable from `qid` by exactly
    /// one of the {subclass_of, instance_of, part_of} edges.
    func neighbors(of qid: UInt64) -> Set<UInt64>
}
