import EngramLib
import Foundation

/// Protocol for on-device embedding generation.
///
/// Conforming types take text and return an `Engram` tagged with the
/// model identity that produced it. Per spec I-4 every stored vector
/// carries the model ID and version — cross-model comparisons are
/// forbidden, so the provider's `modelID` and `modelVersion` are part
/// of the storage record, not just the inference call.
///
/// Implementations are expected to be `Sendable` because embedding
/// jobs run on background tasks so the capture path does not wait on
/// inference (its P99 target is GENIUSLOCUS_ARCHITECTURE_SPEC.md §12.4,
/// "Capture-path latency target", a capture-path target and not an
/// embedding guarantee), and providers
/// are typically shared across actors.
public protocol EmbeddingProvider: Sendable {
    /// Stable identifier for this model (e.g. `"minilm-v6"`). Used
    /// to tag stored vectors and to filter queries to a single model.
    var modelID: String { get }

    /// Semantic version of the model weights (e.g. `"1.0.0"`). A
    /// weight update bumps this string; vectors produced under
    /// different versions cannot be compared.
    var modelVersion: String { get }

    /// Generate an engram for the given text.
    ///
    /// - Parameter text: Input text. Empty input is permitted.
    ///   Conformers MUST return the substrate's canonical zero
    ///   engram (`Engram.zero`) for the empty string. This is the
    ///   cross-provider contract: every `EmbeddingProvider` in the
    ///   kit graph treats the empty string identically, so empty
    ///   rows from different providers collide on the same
    ///   Hamming-distance-0 partition.
    /// - Throws: `SynapseKitError.embeddingFailed` on inference failure,
    ///   `SynapseKitError.modelUnavailable` if the model is not loaded.
    func embed(_ text: String) async throws -> Engram

    /// Generate the pooled dense float vector for the given text — the
    /// float lane's source.
    ///
    /// This is the SAME vector the provider's `embed(_:)` already computes
    /// on the way to the SimHash projection. Providers that run a real
    /// inference pass (MiniLM, mpnet, EmbeddingGemma) override this to
    /// return the pooled vector they would otherwise discard inside
    /// `FloatSimHash.project(...)` — the two outputs come from one
    /// inference pass, so no model is loaded twice and no extra projection
    /// runs. The returned vector is host-endian `[Float]`; the storage
    /// layer serialises it to IEEE-754 little-endian via
    /// `VectorPayload(floats:)`.
    ///
    /// - Parameter text: Input text. Empty input returns an empty array
    ///   (`[]`): there is no dense direction for the empty string, and the
    ///   binary lane already collapses empty input to `Engram.zero`. A
    ///   float lane that returned a zero-filled vector here would surface
    ///   every empty row as a cosine-distance-1 spurious neighbour.
    /// - Returns: the pooled float embedding, or `[]` for empty input.
    /// - Throws: `SynapseKitError.embeddingFailed` by default — float
    ///   embeddings are opt-in. Providers that do not produce a dense
    ///   float vector (the default implementation in
    ///   EmbeddingProvider+Defaults.swift) throw so callers
    ///   must handle the unsupported case explicitly rather than receiving
    ///   a silently-wrong projection of the binary fingerprint.
    func embedFloat(_ text: String) async throws -> [Float]

    /// Generate the binary engram AND the dense float vector for `text` from a
    /// SINGLE inference pass.
    ///
    /// `embed(_:)` already computes the pooled float vector on its way to the
    /// SimHash projection, and `embedFloat(_:)` computes that same vector — so a
    /// caller that needs both (the Corpus ingest float lane) would otherwise run
    /// the provider's inference twice per chunk. Providers that compute-then-
    /// project SHOULD override this to run the inference ONCE and return both
    /// outputs; the default implementation (EmbeddingProvider+Defaults.swift)
    /// runs the two passes separately
    /// for providers that do not override it.
    ///
    /// - Returns: `(engram, floats)`. `floats` is `[]` when the provider opts
    ///   out of the float lane (binary-only providers) or for empty/unresolved
    ///   input — identical to the `embedFloat(_:)` opt-out contract.
    func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float])

    /// Generate engrams for a batch of texts.
    ///
    /// The default implementation (EmbeddingProvider+Defaults.swift) calls
    /// `embed` sequentially;
    /// providers with batched CoreML graphs or other batch-aware
    /// inference paths SHOULD override for throughput. Order of
    /// outputs MUST match the order of inputs.
    ///
    /// An empty input array returns an empty result. Each empty
    /// string in the input array yields `Engram.zero` per the
    /// `embed` contract above.
    func embedBatch(_ texts: [String]) async throws -> [Engram]
}
