// ScopedRecall.swift
//
// The scoped-recall recipe (`moot_recall_scoped`) has two stages.
//
//   1. SCOPE. A short cue ("Bruno Petrov", "Miami", "the budget summit") is
//      searched and its top hits are taken. The cue then seeds facts: the
//      facts nearest it by fact vector, then the facts matching its text by
//      BM25. The source memory of each seed fact joins the scope. Next, the
//      memories that state each seed fact by span vector join, whether or not
//      they were its source. Every drawer a tunnel links to a hit or a fact
//      source joins too. Membership comes from the cue, never from the
//      question.
//   2. SEARCH. The full question is searched inside that scope only, through
//      the unionBest engine. The locus lane's candidates are exactly the scope
//      (LocusKit loads the id set scope-first, LOCUSKIT_SPEC B-11b). The lexical lane
//      ranks the scope's own drawers (GENIUSLOCUSKIT_SPEC lane 2), and the span
//      rerank runs over that head. Rank comes from the question.
//
// A returned drawer passes two tests: it belongs to the cue's neighbourhood,
// and its text answers the question. Connected recall ranks its neighbourhood
// by walk frequency and never re-reads the text against the question. This
// recipe does.
//
// Layer discipline (COGNITIONKIT_SPEC § 7 B-1/B-2): the recipe sequences two
// GLK recall verbs, the GLK fact reads, and the batched tunnel read. It owns
// no math and no substrate state. Read-only (B-6, I-6).

import Foundation
import GeniusLocusKit
import LocusKit

public enum ScopedRecall {

    /// Cue hits that seed the scope. Twenty matches the anchor grab of the
    /// connected and precise recipes. It is wide enough that a cue naming one
    /// life reaches that life's persona card and most distinctive cards, and
    /// narrow enough that an ambiguous cue does not pull in a second life.
    public static let defaultScopeHits = 20

    /// Seed facts taken from each of the two fact reads (vector nearest,
    /// then BM25), before deduplication. Ten per read keeps the fact fan-out
    /// a small multiple of the cue hits. A cue naming one life reaches that
    /// life's facts, not every fact that shares a common word.
    public static let defaultSeedFacts = 10

    /// Memories taken per seed fact from `memoriesForFacts`. Ten per fact: a
    /// fact is usually stated in a handful of cards, and the question
    /// search, not this read, decides which of them rank. No score floor.
    public static let defaultFactMatches = 10

    /// Ceiling on tunnel far-ends added to the scope. It is a denial-of-service
    /// guard, not a ranking knob. A cue that names a person reaches their
    /// profile, and a whole history tunnelled to that profile can run past a
    /// thousand memories. A lower cap would keep only a store-order prefix of
    /// that history. 65,536 matches the recall pool's `recallPoolCeiling`.
    public static let tunnelCap = 65_536

    /// Runs scoped recall. See the file comment for the two stages.
    ///
    /// - Parameters:
    ///   - kit: the GeniusLocusKit actor.
    ///   - handle: the estate to recall against.
    ///   - cue: the short lead that names the neighbourhood.
    ///   - query: the full question searched inside it.
    ///   - filter: the caller's recall filter (e.g. `.currentlyBelieve`).
    ///   - wing: an optional wing every stage is confined to; empty means the
    ///     whole estate.
    ///   - limit: how many ranked matches to return.
    ///   - scopeHits: how many cue hits seed the scope.
    ///   - seedFacts: how many facts each fact read (vector, BM25) seeds.
    ///   - factMatches: how many memories each seed fact adds by span vector.
    ///   - now: the caller's instant. Both GLK recalls and the fact-match
    ///     read run at it. The fact-match read passes it to LocusKit's
    ///     drawer recall, which stamps it only on trace rows. The two GLK
    ///     recalls also release an idle cross encoder, run the lanes and
    ///     key the fetch-cache window at it. It does not decide which
    ///     drawers a read sees.
    /// - Returns: matches in the question search's rank order, each tagged
    ///   with how it entered the scope. Empty when the cue finds no hit, no
    ///   fact source and no fact-matched memory.
    /// - Throws: any upstream GLK recall error, unchanged, except the corpus
    ///   lane being unavailable, which reads as no cue hits.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        cue: String,
        query: String,
        filter: LocusKit.Filter,
        wing: String,
        limit: Int,
        scopeHits: Int = defaultScopeHits,
        seedFacts: Int = defaultSeedFacts,
        factMatches: Int = defaultFactMatches,
        now: Date
    ) async throws -> [ScopedMatch] {
        try await run(
            reads: kit, handle: handle, cue: cue, query: query, filter: filter, wing: wing,
            limit: limit, scopeHits: scopeHits, seedFacts: seedFacts, factMatches: factMatches, now: now)
    }
}
