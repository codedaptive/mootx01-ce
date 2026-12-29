
import Foundation
import LocusKit
import SynapseKit
import SubstrateML

public extension GeniusLocusKit {

    /// Maximum characters carried per borderline snippet.
    static let huntSnippetLimit = 160

    /// BM25 candidate count per probe on the corpus lane.
    ///
    /// Candidate generation is LEXICAL, not vector: a contradiction is two
    /// statements ABOUT THE SAME THING that disagree, and "about the same
    /// thing" is what the persistent BM25 inverted index already answers
    /// cheaply (sub-linear WAND/BMW over posting lists — no full-table vector
    /// scan). This is also the similarity ConflictCue itself keys on (shingle
    /// overlap with negation/value divergence), so BM25 and the screen agree
    /// on what a candidate is: the "30 seconds" / "90 seconds" twins share
    /// every token but the number, so BM25 co-locates them at the very top.
    ///
    /// Binary SimHash candidate generation is degenerate on real estates
    /// (109k estate: 748 items within Hamming ≤ 2, true twin at rank #399),
    /// and a whole-partition float scan is ~3 s per probe. BM25 returns
    /// Drawer IDs directly, so no identity remap is required.
    ///
    /// A small K suffices because BM25 ranks the shared-term twin near the top;
    /// the ConflictCue screen downstream is the precision gate, so this only
    /// bounds the candidate set.
    static let huntBM25CandidateK = 20

    /// Character cap on the BM25 query built from a probe drawer's content.
    ///
    /// `bm25TopKBySource` tokenises the whole query string, and WAND cost grows
    /// with the term count, so querying a large drawer's ENTIRE body makes the
    /// per-probe cost scale with drawer size (measured: per-probe time drifted
    /// up as a sweep reached older, larger drawers). Candidate generation only
    /// needs the probe's TOPIC, and the leading content carries it — a
    /// contradiction is a local disagreement, and the full bodies are compared
    /// by ConflictCue downstream regardless. Capping the query to a leading
    /// slice bounds per-probe cost independent of drawer size; short memories
    /// (the common case) are unaffected because they fall under the cap.
    static let huntBM25QueryCharLimit = 240
}
