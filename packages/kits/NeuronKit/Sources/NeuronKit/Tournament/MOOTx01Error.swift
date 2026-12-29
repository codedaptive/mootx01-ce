// MOOTx01Error.swift
//
// Structured errors raised by NeuronKit's fitter (`bradleyTerry`, BradleyTerry.swift) and its estate-reading lenses.

import Foundation
import IntellectusLib

/// Structured errors raised by NeuronKit's fitter and estate-reading lenses.
/// Per the project convention, this module owns its typed `MOOTx01Error`
/// enum rather than returning optionals plus logging.
public enum MOOTx01Error: Error, Sendable, Equatable {

    /// A `PairwiseOutcome` had `winner == loser`. A competitor cannot
    /// beat itself; this is a programmer error in tally construction,
    /// surfaced rather than silently dropped. Carries the offending ID.
    case selfPairing(competitor: String)

    /// The directed win graph is not strongly connected, so the
    /// maximum-likelihood estimate is not finite.
    ///
    /// Why strong connectivity and not merely "everyone played
    /// someone": the BT MLE is finite and unique if and only if, in the
    /// directed graph with an edge `i → j` whenever `i` beat `j` at
    /// least once, every competitor is reachable from every other
    /// (Ford 1957; Hunter 2004 § 3). A competitor that never wins has
    /// MLE strength −∞; one that never loses has +∞. Every returned score
    /// carries a finite 95% confidence interval, so non-finite estimates
    /// are rejected here. This condition strictly subsumes the simpler
    /// "a competitor or group never compared against the rest" case
    /// (an undirected-disconnected graph is never strongly connected),
    /// so that case throws too.
    case disconnectedComparisonGraph

    /// More competitors than the fitter admits. Bradley-Terry allocates
    /// dense O(n²) matrices and runs up to `bradleyTerryMaxIterations`
    /// O(n²) sweeps, so an unbounded competitor count (e.g. one preference
    /// room per attacker-created room) is a CPU/memory-exhaustion vector.
    /// Carries the offending count.
    case tooManyCompetitors(count: Int)

    /// An estate-reading lens received a row ID that is not a UUID string.
    /// Carries the caller's input; validation happens before reading the estate.
    case invalidRowID(rowID: String)
}
