import GeniusLocusKit
import LocusKit

// MARK: - Server-owned defaults

extension ToolDispatcher {
    /// The canonical unclassified-content sentinel UDC code passed to the
    /// capture seam when the caller does not supply an explicit anchor.
    /// The GeniusLocusKit seam (`capture(_:_:mode:now:)`) classifies the content
    /// via EideticLib.lookup when it sees this sentinel and the content is
    /// non-empty; UNRESOLVED content keeps the sentinel and files at the UDC
    /// root. Matches GeniusLocusKit.unclassifiedSentinel.
    static let defaultLatticeAnchor = LatticeAnchor.udc("000")

    /// Embedding model ID that selects the deterministic vector provider.
    /// GeniusLocusKit resolves "default" to `EmbeddingModelConfig.deterministic`
    /// — the permanent, federation-grade float vector lane (Lane D). The
    /// deterministic provider uses FNV-1a tokenization + FloatSimHash projection,
    /// is model-free, and produces byte-identical vectors cross-device and
    /// cross-port. This is what federation requires: reproducible without any
    /// model bundle or on-device inference runtime.
    ///
    /// The learned semantic vector (the span encoder's MiniLM provider) is an
    /// ADDITIVE on-device lane — a richer, model-dependent signal that
    /// enhances on-device search but cannot serve as the federation vector
    /// (model-dependent → not reproducible cross-device). It does not replace
    /// the deterministic vector; both coexist as separate lanes.
    static let defaultEmbeddingModelID = "default"
}
