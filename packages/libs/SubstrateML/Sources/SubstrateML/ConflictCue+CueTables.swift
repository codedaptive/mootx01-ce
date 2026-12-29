// ConflictCue+CueTables.swift
//
// The negation and marker cue tables of `ConflictCue` (ConflictCue.swift).

import Foundation

extension ConflictCue {
    /// Standalone negation cue tokens. Deliberately excludes bare "no"
    /// (too common in benign contexts); contractions arrive as token
    /// PAIRS under the tokenizer contract and live in
    /// `negationBigrams`.
    static let negationTokens: Set<String> = [
        "not", "never", "without", "stopped", "cannot",
    ]

    /// Negation cue bigrams (adjacent token pairs after tokenizing).
    /// Contractions split at the apostrophe — "isn't" tokenizes to
    /// ("isn", "t") — plus the "no longer" phrase.
    static let negationBigrams: Set<String> = [
        "isn t", "aren t", "wasn t", "weren t", "won t", "don t",
        "doesn t", "didn t", "couldn t", "shouldn t", "wouldn t",
        "hasn t", "haven t", "no longer",
    ]

    /// Revision/supersession marker tokens.
    static let markerTokens: Set<String> = [
        "deprecated", "superseded", "replaced", "obsolete", "reverted",
        "cancelled", "canceled", "renamed", "retracted",
    ]

    /// Revision/supersession marker bigrams.
    static let markerBigrams: Set<String> = [
        "instead of", "moved to", "changed to", "switched to",
    ]
}
