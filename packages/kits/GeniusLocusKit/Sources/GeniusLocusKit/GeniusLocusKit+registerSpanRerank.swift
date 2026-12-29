// GeniusLocusKit+registerSpanRerank.swift
//
// Registering an estate's span rerank seams.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {

    /// Register the span rerank seams for the given estate handle (Encoder
    /// Rerank Program, contract sheet §7/§8): the query-side encoder built from
    /// the active `encoder_models` row, the span-row reader (the estate's
    /// SynapseKit store), and the head size (`encoder_head`, default
    /// `SpanRerankStage.defaultEncoderHead`). The unionBest lane runs the span
    /// rerank stage only while a source is registered; the lifecycle registers
    /// one when the manifest key `embedding_provider` is `"encoder"` and the
    /// model loaded, and registers nothing when the model is unavailable, so an
    /// estate without an encoder recalls lexical-only with no error.
    ///
    /// Re-registering replaces the existing entry; `close` drops it. This
    /// does not mark the `spanEncode` duty's census: `registerSpanEncoder`
    /// marks it when the encoder these seams wrap is registered.
    ///
    /// - Parameters:
    ///   - encoder: the query encoder for the active model.
    ///   - spanVectors: the span-row reader keyed by drawer id.
    ///   - head: the number of lexical candidates the encoder reranks.
    ///   - handle: the estate these seams serve. Must be open.
    func registerSpanRerank(
        _ encoder: any SpanRerankEncoding,
        spanVectors: any SpanVectorReading,
        head: Int = SpanRerankStage.defaultEncoderHead,
        for handle: EstateHandle
    ) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        spanRerankSources[handle] = SpanRerankSource(encoder: encoder, store: spanVectors, head: max(1, head))
    }
}
