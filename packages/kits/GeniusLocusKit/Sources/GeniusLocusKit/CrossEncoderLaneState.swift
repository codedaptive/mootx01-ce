// CrossEncoderLaneState.swift — GeniusLocusKit
//
// The lane state of an estate's cross encoder (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

/// The lane state an estate's cross encoder is in.
enum CrossEncoderLaneState: String, Sendable, Equatable {
    /// The model's files checked out; the scorer is resident or loads at the next rerank.
    case on
    /// The model is missing or does not match its pinned hash.
    case off
    /// The files are present but the last load failed; a retry is pending.
    case temporarilyUnavailable = "temporarily-unavailable"
}
