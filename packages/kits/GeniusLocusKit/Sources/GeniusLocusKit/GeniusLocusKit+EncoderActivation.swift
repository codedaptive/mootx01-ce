// GeniusLocusKit+EncoderActivation.swift
//
// The `"encoder"` value of the `embedding_provider` manifest key: how the
// estate lifecycle turns the active `encoder_models` row into a
// `SpanEncoder`, where the recall rerank stage and the `spanEncode` duty
// fetch it, and the two companion manifest keys (`encoder_head`,
// `encoder_batch`).
//
// The encoder is a rerank stage over the lexical head, not an ensemble
// member: provisioning `"encoder"` leaves the Corpus ensemble exactly as
// configured and registers the encoder beside the VectorStore instead.
//
// Seeding: when the manifest names the encoder and the registry holds no
// active row, the activation at estate open (provision and serve,
// `seedIfAbsent: true`) seeds the bundled arctic-embed-s-w60 row before
// loading it (ruling 2026-09-04: upgrade never creates content; seeding
// belongs to provision and serve). The activation retries the span-encode
// duty and the fact-vector pass make never seed. The upgrade backfill also
// seeds, through `seedDefaultEncoderModel(in:)`, and the activation through
// `seedDefaultEncoderModelIfAbsent(for:)`; both build the row with
// `defaultEncoderModelRow(isActive:)`, keeping one construction site for the
// seed row in GeniusLocusKit+DefaultEncoderRow.swift. Consumers: the GLK
// activation path (at open) and the `mootx01 upgrade` backfill (also behind
// `--backfill-only`).
//
// One encoder, no substitute (ruling 2026-09-28): the span encoder is built
// only from the active `encoder_models` row. A registry with no active row,
// or one that cannot be read, turns the encoder lane OFF for the estate: no
// encoder is registered, nothing is encoded under any model, drawers and
// facts stay owed, one OSLog line per open names the reason, and the
// `span_encode` / `facts.vectors` drain lanes report `encoder off: ...`.

import Foundation
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    /// Records only while `openGeneration`, read by the caller before its
    /// encoder-record read, is still the handle's open (`isStillOpen`). An
    /// activation suspends in that read, and `close`, or a close and reopen,
    /// can run during the suspension. `close` drops the registry entry before
    /// it removes the handle from this set (an await lies between the two),
    /// so this check guarantees: once `close` has dropped the registry entry
    /// a read begun before it records nothing, for that open or a later one,
    /// and a handle recorded before that is removed by it. The once-set never
    /// holds a handle whose close has finished.
    internal func logEncoderLaneOff(_ handle: EstateHandle, since openGeneration: UInt64?, reason: String) {
        guard isStillOpen(handle, since: openGeneration) else { return }
        guard encoderLaneOffLogged.insert(handle).inserted else { return }
        encoderLaneOffLines += 1
        GLKLog.kit.warning(
            "encoder: lane off, \(reason, privacy: .public) (estate: \(handle.estateUUID, privacy: .public))"
        )
    }
}
