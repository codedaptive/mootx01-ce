// ConflictCueKind+ContradictionTier.swift
//
// Part of the lexical conflict screen; the overview is in ConflictCue.swift.

import Foundation

extension ConflictCueKind {
    /// The contradiction tier this cue kind feeds, or `nil` for `none`.
    ///
    /// Tier taxonomy: tier 1 is the typed-KGFact lane — structured
    /// subject/predicate collisions produced elsewhere in the estate,
    /// never by this lexical screen, which is why no case maps to 1
    /// here. Tier 2 is a CONFLICT CANDIDATE — cheap lexical evidence
    /// that two claims are in tension (`negationAsymmetry`,
    /// `markerRevision`, `wordExclusion`). Tier 3 is DIVERGENCE — the
    /// same template with different values (`valueDivergence`), the
    /// highest-precision lexical signal.
    public var contradictionTier: Int? {
        switch self {
        case .valueDivergence: return 3
        case .negationAsymmetry, .markerRevision, .wordExclusion: return 2
        case .none: return nil
        }
    }
}
