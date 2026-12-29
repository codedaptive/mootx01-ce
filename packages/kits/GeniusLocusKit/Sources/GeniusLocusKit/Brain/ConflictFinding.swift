import Foundation
import LocusKit
import SubstrateML

/// One proven-or-notable finding with the redaction input the renderer needs: the
/// MAX sensitivity across both endpoints, counting each endpoint's own
/// KGFact as well as the drawer it was extracted from (M0 §8 — the
/// report ceiling is the max of sources; rendering applies grants).
public struct ConflictFinding: Sendable, Equatable {
    public let outcome: ConflictOutcome
    /// Raw `AdjectiveSensitivity` value of the most sensitive input to
    /// the pair: either endpoint's KGFact or either endpoint's source
    /// drawer. A fact carries its own sensitivity axis, independent of
    /// the drawer it came from, so a Restricted fact filed against a
    /// Normal drawer redacts the finding here. Any input whose
    /// sensitivity could not be resolved counts as the MAXIMUM tier
    /// (`.secret`), never as `.normal` — see `ConflictSweepCore.ceiling`
    /// for why this direction is the safe one.
    public let sensitivityCeilingRaw: Int
}
