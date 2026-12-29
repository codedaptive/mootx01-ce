// CrossEncoderUse.swift — GeniusLocusKit
//
// The hold a stage run takes on the lane's scorer (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

/// Marks that a stage run holds the lane's scorer, so the stage can release
/// the hold once on every exit path.
final class CrossEncoderUse: @unchecked Sendable {
    var held = false
}
