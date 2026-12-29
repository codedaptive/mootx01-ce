// Lexicon.swift
//
// The FDC canonicalization lexicon (cookbook §3.1) and its deterministic
// build procedure. The lexicon is a flat map `stem(normalize(token)) ->
// conceptID` used by Step 2 of the encoder: a surface token is normalized
// and Porter2-stemmed, then looked up here to collapse synonyms onto one
// concept identity so two independent devices land the same code.
//
// Built from two public-domain sources (cookbook §2/§3.1). Wikidata provides
// the concept IDs (the shared Q-ID is the federation identity); WordNet fills
// the coverage gaps and disambiguates word senses:
//   - Wikidata: surface forms (rdfs:label + skos:altLabel) -> Q-ID, plus the
//     WordNet-synset -> Q-ID mapping (property P8814). The primary concept-ID
//     source. Strong on named entities and multilingual coverage.
//   - WordNet (Princeton): a lemma's synsets in frequency order (sense 0 =
//     primary). Used to disambiguate which Q-ID a common word means, and — only
//     where no Q-ID exists for the concept — to supply a stable "wn:<offset>-
//     <pos>" fallback (the genuine coverage gap).
//
// Build procedure and the deterministic conflict-resolution rule are
// specified in docs/engineering/FDC_ENCODER_COOKBOOK.md §3.1.1 (Lexicon Build Procedure).
// The key derivation (Normalizer.normalize then Stemmer.stem) is identical
// to the runtime so build-time and runtime keys agree bit-for-bit.

import Foundation

/// A pinned, versioned canonicalization lexicon: `stem(normalize(token)) ->
/// conceptID`. Codable for the bundled JSON artifact; entry order is not
/// significant (lookup is by key) but is emitted sorted for byte-stable diffs.
public struct CanonicalizationLexicon: Sendable, Codable, Equatable {
    /// Pinned lexicon version. Part of the FDC agreement protocol: two
    /// encoders must share this version or their bags can diverge.
    public let version: String
    /// Language scope (ISO code). English ("en") ships by default.
    public let language: String
    /// The flat map. Keys are stemmed/normalized surface forms; values are
    /// concept IDs — a Wikidata Q-ID ("Q144") or a WordNet fallback
    /// ("wn:02086723-n").
    public let entries: [String: String]

    public init(version: String, language: String, entries: [String: String]) {
        self.version = version
        self.language = language
        self.entries = entries
    }
}
