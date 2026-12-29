// GeniusLocusKit+crossEncoderLaneState.swift — GeniusLocusKit
//
// The lane state of an estate's cross encoder (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

extension GeniusLocusKit {

    /// The lane state of `handle`'s cross encoder, or nil when no check has
    /// run (or the build cannot load one).
    func crossEncoderLaneState(for handle: EstateHandle) -> CrossEncoderLaneState? {
        switch pairScorers[handle] {
        case nil: return nil
        case .off?: return .off
        case .idle?, .loading?, .resident?: return .on
        case .retrying?: return .temporarilyUnavailable
        }
    }
}
