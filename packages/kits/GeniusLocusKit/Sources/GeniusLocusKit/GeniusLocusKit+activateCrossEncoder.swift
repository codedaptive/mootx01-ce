// GeniusLocusKit+activateCrossEncoder.swift — GeniusLocusKit
//
// CHECK: the cross encoder's model check at open (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit

extension GeniusLocusKit {

    /// CHECK the packaged cross encoder's model for `handle` and record the
    /// lane state now; load nothing. The check is the resolver's own
    /// integrity check (required files present, `vocab.txt` sha256 equal to
    /// the profile's pin). Idempotent: a recorded state, including a scorer a
    /// host registered, is kept, so a reopen never checks twice. A build
    /// without the `CrossEncoder` trait has nothing to check and leaves the
    /// slot alone; a rerank reports the capability as off. Called from
    /// `wireSubstores` right after the span encoder activates, and by the
    /// first rerank on an estate that never opened through the encoder provider.
    func activateCrossEncoder(for handle: EstateHandle) {
#if MOOTX01_CROSS_ENCODER
        guard pairScorers[handle] == nil else { return }
        if let directory = modelDirectoryResolver.encoderModelDirectory(for: CrossEncoderProfile.minilmL6.modelID) {
            pairScorers[handle] = .idle(directory: directory)
        } else {
            pairScorers[handle] = .off(reason: CrossEncoderStage.Reason.modelUnavailable)
        }
        if let line = crossEncoderLaneLine(for: handle) {
            GLKLog.kit.notice("\(line, privacy: .public)")
        }
#endif
    }
}
