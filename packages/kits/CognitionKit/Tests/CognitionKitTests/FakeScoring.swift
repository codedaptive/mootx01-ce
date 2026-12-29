// FakeScoring.swift
//
// Which scoring providers the estate behind a fake recall has.

import Foundation

/// The scoring providers of the estate a fake recall stands for.
enum FakeScoring {
    /// None is registered (an in-memory estate with no corpus). A scored
    /// request under `.allowDegraded` degrades to the bitmap scan of the
    /// frame-admitted rows, newest first; hybridRecall's scoring-evidence gate
    /// drops those hits, so its scored lane adds nothing.
    case degraded
    /// A BM25 corpus and a vector store hold every drawer: under a query the
    /// BM25 hits lead, the rows that share a word with it, most shared words
    /// first (`fakeLexicalLead`); every other frame-admitted row follows as a
    /// Hamming-lane hit, in frame order, since a frontier of at least 64
    /// reaches every engram of these small estates. The locus lane supplies
    /// nothing under a query (RecallDirector `recallUnionBest`, ruling
    /// 2026-09-28).
    case indexed
}
