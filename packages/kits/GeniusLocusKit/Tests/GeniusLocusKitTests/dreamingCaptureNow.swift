// dreamingCaptureNow.swift
// The capture instant the DreamingQueueTests suite passes to `capture` and to
// corpus indexing.

import Foundation

/// A fixed instant, so no dreaming queue test reads the clock when it captures.
let dreamingCaptureNow = Date(timeIntervalSince1970: 1_709_618_828)
