// TokenCompaction+Tables.swift
//
// The fixed drop and rewrite tables of `TokenCompaction` (TokenCompaction.swift).

import Foundation

extension TokenCompaction {
    // MARK: - Fixed tables (v1 — changing ANY entry is a pipeline-version bump)

    /// Single-word drops (rule 2), matched against the lowercase word core.
    /// Conservative by construction: articles, unambiguous intensifier
    /// fillers, pleasantries, discourse adverbs, and the bare present
    /// copulas. NO negations, NO quantifiers, NO modality words
    /// (maybe/might/possibly change a proposition's force and stay),
    /// NO past copulas (was/were carry tense).
    static let stopwords: Set<String> = [
        // articles
        "a", "an", "the",
        // intensifier fillers
        "really", "very", "quite", "actually", "basically", "literally",
        "honestly", "frankly",
        // discourse
        "anyway",
        // pleasantries
        "please",
        // bare present copulas (identity/property assertions keep their
        // meaning telegraphically: "color is blue" → "color blue")
        "is", "are", "am",
    ]

    /// Multi-word rewrites (rule 3), matched on lowercase word cores,
    /// longest match first at each position. Replacement words are
    /// emitted lowercase; sentence recapitalization repairs casing.
    /// An empty replacement drops the phrase (perfect-passive
    /// auxiliaries, filler idioms).
    static let phrases: [(match: [String], replacement: [String])] = [
        (["due", "to", "the", "fact", "that"], ["because"]),
        (["at", "this", "point", "in", "time"], ["now"]),
        (["in", "the", "event", "that"], ["if"]),
        (["as", "a", "result", "of"], ["because", "of"]),
        (["with", "regard", "to"], ["regarding"]),
        (["in", "order", "to"], ["to"]),
        (["make", "sure", "to"], []),
        (["has", "been"], []),
        (["have", "been"], []),
        (["had", "been"], []),
        (["kind", "of"], []),
        (["sort", "of"], []),
        (["of", "course"], []),
    ]
}
