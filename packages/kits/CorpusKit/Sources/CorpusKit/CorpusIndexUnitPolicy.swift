// CorpusIndexUnitPolicy.swift
// What one derived index entry covers.

/// The index-unit policy: what one derived index entry covers.
public enum CorpusIndexUnitPolicy: Sendable, Equatable {
    /// One index unit per canonical content row — the DEFAULT everywhere
    /// and the ONLY policy attached mode accepts.
    case wholeContent
#if CORPUSKIT_STANDALONE_PASSAGES
    /// Standalone-only: optional token-budgeted passages. Boundaries use
    /// CorpusKit's versioned tokenizer — never a character-count threshold.
    /// `overlapTokens` may be zero and must be smaller than `windowTokens`.
    /// Passage rows are ranges over canonical text; they never copy text and
    /// never change result identity. This case is not compiled into the
    /// GLK/MOOTx01 dependency build.
    case tokenWindows(windowTokens: Int, overlapTokens: Int)
#endif
}
