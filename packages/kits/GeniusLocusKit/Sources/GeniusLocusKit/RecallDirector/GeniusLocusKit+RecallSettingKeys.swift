import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// The estate-manifest key carrying the OPTIMIZER-OWNED default lane
    /// weights: a JSON object of lane key → signed float.
    /// The optimizer emits it; the product only CONSUMES it (the
    /// benchmarker/optimizer split — weights are selection-brain output,
    /// never product-computed).
    static var laneWeightsMetaKey: String { "lane_weights" }

    /// The estate-manifest key carrying the OPTIMIZER-OWNED recall-tuning
    /// envelope: a JSON object with the four recall knobs
    /// (`rrf_k`, `mmr_lambda`, `rrf_bm25_weight`, `rrf_vector_weight`).
    /// Same precedence and fail-quiet contract as `laneWeightsMetaKey`:
    /// the optimizer emits it; the product only reads it; a missing or
    /// malformed key falls back to `RecallTuningManifest.default` (spec
    /// constants), so no estate migration is required.
    static var recallTuningMetaKey: String { "recall_tuning" }

    /// The estate-manifest key carrying the OPTIMIZER-OWNED embedding-provider
    /// selection: a plain string holding the `EmbeddingProvider.modelID` of
    /// the provider to use when constructing the Corpus ensemble for this
    /// estate. Absent key → the default ensemble (RI and LSA, always on) —
    /// no estate migration required.
    ///
    /// Same optimizer-owned, fail-quiet contract as `laneWeightsMetaKey` and
    /// `recallTuningMetaKey`: the benchmarker/optimizer selects the provider;
    /// the product only reads the selection.
    static var embeddingProviderMetaKey: String { "embedding_provider" }

    /// The estate-manifest key carrying the OPTIMIZER-OWNED door-selection
    /// config: a JSON object with the `scoring` field storing the winning
    /// `GLKRecallScoring` rawValue for this corpus. The quality optimizer
    /// emits it via `GeniusLocusKit.provisionDoorConfig(_:for:)` from its
    /// full-coverage arm-comparison evidence.
    ///
    /// Same optimizer-owned, fail-quiet contract as `laneWeightsMetaKey`,
    /// `recallTuningMetaKey`, and `embeddingProviderMetaKey`: the optimizer
    /// selects the door; the product only reads it. Absent key → `.default`
    /// (scoring = `.matrixAware`) — byte-identical to today's behaviour.
    static var doorConfigMetaKey: String { "door_config" }

    /// The preferences-table setting key carrying the USER-OWNED
    /// modes-preference config (`EstateSettingKeys.modesConfig`): a JSON object
    /// with `sticky_enabled` (Bool, default `true`) and `coaching_calls` (Int,
    /// default `25`, `0 = off`). The user sets it via
    /// `GeniusLocusKit.provisionModesConfig(_:for:now:)`; AriaMcpKit reads it
    /// at session start through `provisionedModesConfig(for:)` and applies it
    /// to `ModeSessionState`. Absent row → `ModesManifest.default`.
    static var modesConfigKey: String { EstateSettingKeys.modesConfig }

    /// The preferences-table setting key controlling the cross-encoder recall
    /// route. Values are `"on"` / `"off"`; an absent row reads as `"on"` (ON
    /// is the ruled product default; the 1.8 → 1.9 format step seeds it on
    /// populated estates). Derived from Route 1's preference key so the key
    /// the table read uses and the key the router reports are one string by
    /// construction.
    static var crossEncoderRoutingKey: String { crossEncoderRoute.preferenceKey }
}
