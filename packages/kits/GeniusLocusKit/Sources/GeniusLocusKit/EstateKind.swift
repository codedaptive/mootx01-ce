import Foundation

// EstateKind.swift — which sub-stores a provisioned estate requires
// (provisioning overview: EstateProvisionParams.swift).

// MARK: - EstateKind

/// The composition kind of a provisioned estate.
///
/// Kind governs which sub-stores are provisioned and wired when an estate
/// is created through `GeniusLocusKit.provision(...)`. The kind is written
/// to the manifest's `framework_profile` prefix so it survives process
/// restarts and can be read back by `GeniusLocusKit.open` to reconstruct
/// the wiring without the caller re-specifying it.
///
/// Per GENIUSLOCUSKIT_SPEC § PROVISION, EstateKind:
///   - `.glk`         — full composition (LocusKit + SynapseKit + CorpusKit)
///   - `.corpusOnly`  — LocusKit core + CorpusKit (no standalone VectorStore)
///   - `.locusOnly`   — LocusKit only (no Corpus, no VectorStore)
///
/// The kind determines the minimum viable storage the caller must supply.
/// A `.locusOnly` estate requires only one storage backend; a `.glk` estate
/// may share one backend (vectors + corpus in the same SQLite file via
/// multi-schema `migrate`) or use separate backends — the caller decides.
public enum EstateKind: String, Sendable, Equatable, CaseIterable {

    /// Full composition: LocusKit + SynapseKit + CorpusKit.
    ///
    /// The write-gate, audit trail, vector index, and BM25 recall are all
    /// wired at provision time. The estate supports all nine ARIA verbs and
    /// the hybrid recall lanes.
    case glk = "GLK"

    /// LocusKit core + CorpusKit. No standalone VectorStore registration.
    ///
    /// Corpus is wired (BM25 + vector inside Corpus) but no VectorStore is
    /// separately registered for vector-only recall. Hybrid and CorpusOnly
    /// lanes are available; the standalone vector lane (registered
    /// VectorStore) is absent.
    case corpusOnly = "CorpusOnly"

    /// LocusKit only.
    ///
    /// No Corpus, no VectorStore registered. All nine verbs are available;
    /// recall is bitmap-filter only (locusOnly lane). Lightweight estates
    /// for structured-memory-only use cases.
    case locusOnly = "LocusOnly"
}
