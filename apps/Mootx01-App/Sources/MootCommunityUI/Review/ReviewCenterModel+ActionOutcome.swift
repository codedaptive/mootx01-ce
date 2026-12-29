import Foundation

// MARK: - ReviewActionOutcome Identifiable shim
//
// SwiftUI animation uses `value: model.lastActionOutcome != nil` (Bool), so
// the outcome itself doesn't need Identifiable here. The animation expression
// avoids comparing ReviewActionOutcome directly in the view.

extension ReviewCenterModel {
    // Exposes the outcome nil-check for the banner animation binding, keeping
    // the model's `lastActionOutcome` setter private.
    var hasActionOutcome: Bool { lastActionOutcome != nil }
}
