// CorpusOperatingMode.swift
// The operating mode a Corpus is constructed in.

/// The operating mode a Corpus is constructed in.
public enum CorpusOperatingMode: Sendable, Equatable {
    /// CorpusKit owns canonical documents (`CorpusDocumentStore`).
    case standalone
    /// Content is canonical elsewhere (LocusKit Drawers via the GLK
    /// adapter); CorpusKit stores only rebuildable derived state.
    case attached
}
