// recallRoutes.swift — GeniusLocusKit
// The apply function beside it is in applyRecallRoutes.swift.

import CorpusKit

// MARK: — Recall router

/// The ordered route list the director applies once per scored recall.
/// `applyRecallRoutes` fires the first entry whose preference is on and whose
/// predicate is true, then stops. Adding a route is appending an entry here
/// (with its own preference key, predicate and transform); the apply function
/// does not change.
let recallRoutes: [RecallRoute] = [crossEncoderRoute]
