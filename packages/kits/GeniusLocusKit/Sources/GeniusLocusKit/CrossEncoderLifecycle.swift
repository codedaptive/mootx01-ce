// CrossEncoderLifecycle.swift — GeniusLocusKit
//
// The cross encoder's lifecycle on an estate: CHECK at open, LOAD at the
// first rerank, RELEASE after an idle spell, RETRY after a failed load.
// CROSSENCODER_SPEC § 5.9 owns the contract and
// `SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json` pins the
// three timing values below and the retry schedule they produce.
//
// Lane states (`CrossEncoderLaneState`): `on` (files checked; resident or
// idle), `off` (model missing or mismatched; stays off until the next open
// finds it installed) and `temporarily-unavailable` (files present, load
// failed; reranking is skipped and the load retried after a growing wait).
//
// Time is the verb's `now` (the recall call's `Date`): nothing here reads a
// clock of its own.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

// MARK: - The three timing values
//
// The only place they are written. Everything else reads them through
// `CrossEncoderTimings`, whose defaults are these constants; tests shorten
// them through `setCrossEncoderTimings(_:)`, never by editing the constants.
// The shared fixture pins the same values, in milliseconds.

enum CrossEncoderLifecycle {
    /// How long a loaded cross encoder may sit without a rerank before it is
    /// released, in seconds (15 minutes). The model is hundreds of megabytes
    /// of resident weights; a session that pauses longer than a coffee break
    /// gives the memory back and pays one load on its next rerank.
    static let idleUnloadSeconds: TimeInterval = 15 * 60

    /// The wait before the first retry of a failed load, in seconds (30): long
    /// enough not to hammer a machine that is out of memory or busy, short
    /// enough that a transient refusal clears within a minute. Each further
    /// consecutive failure doubles the wait.
    static let retryStartSeconds: TimeInterval = 30

    /// The longest retry wait, in seconds (30 minutes): the doubling stops
    /// here, so a lane that stays dark is still tried twice an hour.
    static let retryCapSeconds: TimeInterval = 30 * 60
}
