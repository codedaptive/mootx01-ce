// GeniusLocusKit+isSpanRerankRegistered.swift
//
// Whether the span rerank stage is registered (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    /// Whether the span rerank stage is registered for `handle`: the encoder
    /// loaded and the estate's VectorStore was registered, so unionBest
    /// recall reranks the lexical head. False on an estate with no encoder,
    /// on a CorpusOnly estate (duty-side encoder only) and for a stale handle.
    func isSpanRerankRegistered(for handle: EstateHandle) -> Bool {
        spanRerankSources[handle] != nil
    }
}
