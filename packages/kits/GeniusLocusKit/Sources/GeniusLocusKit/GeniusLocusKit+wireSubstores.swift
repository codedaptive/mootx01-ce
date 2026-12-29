// GeniusLocusKit+wireSubstores.swift
//
// Over 150 lines: wireSubstores(...) is one function; splitting its body would be a logic change.
// `wireSubstores`: wiring an open estate's semantic sub-stores, with its provider helper.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import IntellectusLib
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Wire an open estate's semantic sub-stores (Corpus + VectorStore + encode
    /// queue) according to its composition kind.
    ///
    /// This is the single seam that lights an estate's semantic recall lanes.
    /// `provision` calls it after stamping the manifest and opening the
    /// estate; the serve entry points (`mootx01 serve`, `aria-mcp`) call it
    /// after a bare `open(storage:owner:)` so a served estate gets the same
    /// wiring without re-stamping the manifest. `open` alone admits a BARE
    /// estate — LocusKit BM25/structural recall works, but `corpusKits` and
    /// `vectorStores` stay empty, so dense/vector recall is dark and the
    /// fingerprint lane is inert. This call closes that gap.
    ///
    /// Idempotent: `registerCorpus`/`registerVectorStore` replace any existing
    /// entry and `Corpus.mountIngestQueue` is a no-op when already mounted, so
    /// calling it again on a reopened estate is safe.
    ///
    /// - Parameters:
    ///   - handle: The open estate handle to wire. Must already be in the registry.
    ///   - kind: The composition profile that decides which sub-stores to wire.
    ///   - backingStorage: The storage the Corpus and VectorStore are built on —
    ///     the estate's own storage for a served estate.
    ///   - embeddingModels: The recall ensemble for the Corpus. Defaults to the
    ///     estate-wide Random Indexing ensemble (`CorpusEnsemble.defaultEnsemble()`); GLK owns per-wing LSA separately.
    ///   - now: The instant the wiring stamps: provider reconciliation, the
    ///     born-empty centroid token, and the deferred rollup recovery's roots.
    /// - Throws: A storage/schema error if a sub-store cannot be opened.
    func wireSubstores(
        for handle: EstateHandle,
        kind: EstateKind,
        backingStorage: any Storage,
        embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
        frozen: Bool = false,
        now: Date
    ) async throws {
        switch kind {
        case .glk:
            try await EstateFormatStore(storage: backingStorage).requireCurrent()
            if frozen,
               let historical = GeniusLocusKitSchema.frozenEstateSchemaDeclaration(
                   storedVersion: try await backingStorage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID)) {
                try await backingStorage.openExisting(schema: historical)
            } else if try !Self.isSameInstance(backingStorage, openStorage(handle)) {
                try await GeniusLocusKitSchema.openBackingLayout(on: backingStorage)
            } else {
                try await GeniusLocusKitSchema.openEstateLayout(on: backingStorage)
            }
            // Read the provisioned embedding_provider manifest key and augment the
            // ensemble with the matching float/dense provider. Absent key or unknown
            // ID → caller-supplied ensemble unchanged. `"encoder"` leaves the
            // ensemble unchanged and registers the span encoder on the estate
            // instead. The Apple NL providers apply only where NaturalLanguage is
            // available.
            let resolvedModels = await applyProvisionedEmbeddingProvider(
                baseModels: embeddingModels, for: handle)
            let estateObj = try estate(for: handle)
            let corpus = try await CorpusContentEngine(
                storage: backingStorage,
                configuration: CorpusContentConfiguration(
                    mode: .attached, indexUnit: .wholeContent),
                source: LocusDrawerCorpusContentSource(estate: estateObj),
                models: resolvedModels, frozen: frozen, claimGate: frozen ? nil : foregroundGate)
            if !frozen { try await corpus.reconcileConfiguredProviders(now: now) }
            try await registerCorpus(corpus, for: handle)
            registerCorpusIndexState(CorpusIndexStateStore(storage: backingStorage), for: handle)
            // BORROW Corpus's single dense VectorStore for GLK's scored-recall
            // vector lane rather than constructing a second VectorStore over the
            // same `vectors` table. A second store would hold an identical
            // whole-table resident array (the binary fetch is filtered only by
            // kind, not model) and double the cold-start table scan. Its sidecar
            // writes would also invalidate the other store's whole-table live
            // count. One shared store is one resident array and one sidecar, kept
            // in sync by every write (Drawer corpus vectors, fingerprint lane, span rows).
            // CorpusKit owns the dense vector lane; GLK reaches it through Corpus's
            // public accessor (no reaching around the kit).
            let vectorStore = await corpus.sharedVectorStore
            registerVectorStore(vectorStore, for: handle)
            // Span encoder activation runs AFTER the VectorStore is registered:
            // on a non-frozen open `activateSpanEncoder` first seeds the
            // encoder_models row when the registry has no active row (seeding
            // belongs to provision and serve, not upgrade; a frozen open never
            // seeds), then registers the rerank stage only when it can find the
            // estate's store (the span rows live there). Activating inside
            // `applyProvisionedEmbeddingProvider` above would register the
            // duty-side encoder and silently skip the rerank stage.
            await activateSpanEncoderIfProvisioned(for: handle, seedIfAbsent: !frozen)
            // The cross encoder's model is CHECKED here and the lane state
            // reported at once; it loads at the first rerank and is released
            // when idle (CrossEncoderLifecycle.swift). A missing or mismatched
            // model turns the lane off until the next open finds it installed.
            if let provisionedID = try? await provisionedEmbeddingProvider(for: handle),
               provisionedID == Self.encoderProviderID {
                activateCrossEncoder(for: handle)
            }
            // CorpusKit owns the encode pipeline: mount the Corpus's own ingest
            // queue + drain worker pool, and wire its onEncoded callback to roll
            // up the touched LocusKit rooms for each encoded batch. GLK's only
            // role is to coordinate the two kits — it never performs the encode.
            // The regular capture path enqueues into the Corpus queue; the
            // Corpus drain worker ingests, lighting the semantic recall lanes.
            //
            // Install the onEncoded encode rider (room rollup + A2 marker +
            // structural fingerprint lane entry) BEFORE the mount below: the
            // mount opens the persisted queue.sqlite and starts the drain
            // worker immediately, so at serve open a resumed encode backlog can
            // begin draining on the worker's first pass. Those resumed batches
            // must find the rider already installed or they encode without the
            // rider's work for exactly those rows. Provision mounts an empty
            // queue, so this ordering is equally correct there.
            if !frozen {
                do { try await noteContainerCentroidsBornEmpty(handle, now: now) }
                catch { GLKLog.kit.warning("born-empty centroid token not written: \(error, privacy: .public)") }
                await wireCorpusRoomRollup(corpus, for: handle)
                try await corpus.mountIngestQueue()
            }
            GLKLog.kit.info(
                "wired GLK estate \(handle.estateUUID, privacy: .public) (Corpus + VectorStore + encode queue)"
            )

        case .corpusOnly:
            try await EstateFormatStore(storage: backingStorage).requireCurrent()
            // Read the provisioned embedding_provider manifest key and augment the
            // ensemble with the matching float/dense provider. Same policy as the
            // .glk case: absent key or unknown ID → caller-supplied ensemble unchanged.
            let resolvedModels = await applyProvisionedEmbeddingProvider(
                baseModels: embeddingModels, for: handle)
            let estateObj = try estate(for: handle)
            let corpus = try await CorpusContentEngine(
                storage: backingStorage,
                configuration: CorpusContentConfiguration(
                    mode: .attached, indexUnit: .wholeContent),
                source: LocusDrawerCorpusContentSource(estate: estateObj),
                models: resolvedModels, frozen: frozen, claimGate: frozen ? nil : foregroundGate)
            if !frozen { try await corpus.reconcileConfiguredProviders(now: now) }
            try await registerCorpus(corpus, for: handle)
            registerCorpusIndexState(CorpusIndexStateStore(storage: backingStorage), for: handle)
            // No VectorStore on a CorpusOnly estate: activation registers the
            // duty-side encoder only and logs that the rerank stage is absent.
            await activateSpanEncoderIfProvisioned(for: handle, seedIfAbsent: !frozen)
            // A CorpusOnly estate also feeds its Corpus from capture: wire the
            // room rollup and mount the Corpus-owned ingest queue + drain
            // worker. Rider BEFORE mount, same ordering rule as the .glk case
            // above: the mount starts the drain worker on the persisted queue,
            // and a resumed serve-open backlog must never encode ahead of the
            // encode rider.
            if !frozen {
                await wireCorpusRoomRollup(corpus, for: handle)
                try await corpus.mountIngestQueue()
            }
            GLKLog.kit.info(
                "wired CorpusOnly estate \(handle.estateUUID, privacy: .public) (Corpus + encode queue)"
            )

        case .locusOnly:
            // LocusKit only. No sub-store wiring needed.
            GLKLog.kit.info(
                "wired LocusOnly estate \(handle.estateUUID, privacy: .public) (LocusKit only)"
            )
        }
    }

    /// Read the provisioned `embedding_provider` manifest key and augment
    /// `baseModels` with the matching float/dense provider.
    ///
    /// Called from `wireSubstores` for `.glk` and `.corpusOnly` kinds before
    /// `CorpusContentEngine` is constructed. `.locusOnly` has no Corpus so
    /// this helper is never called for it.
    ///
    /// ## Selection policy
    ///
    ///   - **Absent key (nil or empty string):** return `baseModels` unchanged.
    ///     The result is byte-identical to the caller-supplied ensemble. No estate
    ///     migration is required.
    ///   - **`"apple-nl-v1"`:** append `.nlEmbedding(provider: AppleNLProvider())`
    ///     to `baseModels`. The Apple NL provider opts out gracefully (returns `[]`)
    ///     when the OS has no sentence-embedding model for the configured language.
    ///   - **`"neural-embed-v1"`:** append `.nlEmbedding(provider: NeuralEmbedProvider())`
    ///     — the engine-neutral provider. Same graceful opt-out contract.
    ///   - **`"encoder"`:** return `baseModels` unchanged and activate the span
    ///     encoder (`activateSpanEncoder(for:seedIfAbsent:)`, GeniusLocusKit+EncoderActivation.swift). The
    ///     encoder reranks the lexical head and is registered beside the
    ///     VectorStore; it is never an ensemble member.
    ///   - **Unknown ID:** emit one OSLog warning on the `GeniusLocusKit` category
    ///     (routes to stderr via `os_log` on macOS/iOS) so a silently-ignored
    ///     selection cannot mislabel benchmark arms. Return `baseModels` unchanged.
    ///
    /// ## Port availability
    ///
    /// The `encoder` id is handled before either platform gate below. The Apple NL
    /// providers are gated `#if canImport(NaturalLanguage)` and the `AppleEncoders`
    /// package trait (Swift define `APPLE_ENCODERS`). `apple-nl-v1` and
    /// `neural-embed-v1` are selected only where both hold. On a NaturalLanguage
    /// platform every other provisioned id, including either Apple id when the trait
    /// is off, is logged as unknown. On a platform without NaturalLanguage every
    /// non-`encoder` id is logged as unselectable.
    ///
    /// - Parameters:
    ///   - baseModels: The caller-supplied ensemble (default: five-signal default).
    ///   - handle: The open estate handle; used to read the manifest.
    /// - Returns: The (possibly augmented) ensemble to pass to `CorpusContentEngine`.
    private func applyProvisionedEmbeddingProvider(
        baseModels: [EmbeddingModel],
        for handle: EstateHandle
    ) async -> [EmbeddingModel] {
        // Read the provisioned model ID. Absent key (nil) and empty string both
        // mean "use the caller-supplied ensemble unchanged." try? suppresses any
        // estate-not-found error (stale handle) — the Corpus construction that
        // follows will also fail if the handle is stale, producing the correct error.
        guard let provisionedID = try? await provisionedEmbeddingProvider(for: handle),
              !provisionedID.isEmpty else {
            // Absent key → byte-identical to the caller-supplied ensemble. No log.
            return baseModels
        }

        if provisionedID == Self.encoderProviderID {
            // The span encoder is a rerank stage over the BM25 head, not an
            // ensemble member: the lexical document and the dense families stay
            // exactly as configured. Activation happens in `wireSubstores`
            // through `activateSpanEncoderIfProvisioned` once the estate's
            // VectorStore is registered (the rerank stage needs it). Activation
            // at a non-frozen open also seeds the encoder_models row when the
            // registry has no active row.
            return baseModels
        }

#if canImport(NaturalLanguage)
        switch provisionedID {
        #if APPLE_ENCODERS
        // Apple encoder cases compiled only when the AppleEncoders trait is on
        // (off by default). The providers (AppleNLProvider, NeuralEmbedProvider)
        // live in CorpusKitProviders behind the same APPLE_ENCODERS guard. They
        // are kept for iOS and Apple cloud compute; see CorpusKit/Package.swift
        // for the switch rationale.
        case "apple-nl-v1":
            // Apple NL unnormalized provider: adds the raw-magnitude float lane on
            // top of the distributional ensemble. ITEM-LOCAL: the vector is a pure
            // function of the text computed at write time; no training step is required.
            // AppleNLProvider.embedFloat opts out gracefully (returns []) when the OS
            // has no sentence-embedding model for the configured language (absent-lane
            // contract), so the lane is dark rather than crashing on systems without
            // the OS asset. The distributional providers in baseModels are always
            // wired alongside it.
            return baseModels + [.nlEmbedding(provider: AppleNLProvider())]
        case "neural-embed-v1":
            // Engine-neutral provider: NLTagger word tokens mean-pooled over
            // NLEmbedding word vectors, UNNORMALIZED. Same opt-in-only policy
            // as apple-nl-v1: NEVER part of the default ensemble; joins only when
            // provisioned. Opts out gracefully (returns []) when the OS has no
            // word-embedding model for the language, so the lane goes dark rather
            // than crashing. The distributional providers in baseModels are always
            // wired alongside it.
            return baseModels + [.nlEmbedding(provider: NeuralEmbedProvider())]
        #endif // APPLE_ENCODERS
        default:
            // Unknown provisioned ID — fall back to the caller-supplied ensemble.
            // One warning per open so a silently-ignored selection cannot mislabel
            // benchmark arms. The estate UUID is included for log correlation.
            GLKLog.kit.warning(
                "wireSubstores: unknown provisioned embedding_provider '\(provisionedID, privacy: .public)' falling back to default ensemble (estate: \(handle.estateUUID, privacy: .public))"
            )
            return baseModels
        }
#else
        // NaturalLanguage is unavailable on this platform. Any provisioned model ID
        // requiring it is treated as unknown. Emit one warning so the caller can
        // diagnose unexpected ensemble fallbacks in logs.
        GLKLog.kit.warning(
            "wireSubstores: provisioned embedding_provider '\(provisionedID, privacy: .public)' cannot be selected (NaturalLanguage unavailable on this platform) falling back to default ensemble (estate: \(handle.estateUUID, privacy: .public))"
        )
        return baseModels
#endif
    }
}
