// GeniusLocusKit+activateSpanEncoderIfProvisioned.swift
//
// Span encoder activation when the manifest provisions the encoder.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Activate the span encoder when the manifest's `embedding_provider` is
    /// `"encoder"`. Absent or other keys do nothing; the failure contract of
    /// `activateSpanEncoder` applies (no active encoder recorded → lane off,
    /// logged once per open; seed failure logged, activation reads the
    /// registry as it stands).
    ///
    /// `seedIfAbsent` is `true` only from `wireSubstores` on a non-frozen
    /// open (provision and serve), after the Corpus (and, on a GLK estate,
    /// the VectorStore) is registered, so the encoder_models row is seeded
    /// when absent and the rerank stage attaches to the store.
    func activateSpanEncoderIfProvisioned(for handle: EstateHandle, seedIfAbsent: Bool) async {
        guard let provisionedID = try? await provisionedEmbeddingProvider(for: handle),
              provisionedID == Self.encoderProviderID else {
            return
        }
        await activateSpanEncoder(for: handle, seedIfAbsent: seedIfAbsent)
    }
}
