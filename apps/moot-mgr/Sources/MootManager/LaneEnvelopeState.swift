// LaneEnvelopeState.swift
//
// Recognises the state of an envelope-only Community write reply: a write
// reply may carry only its envelope, so its whole `structuredContent` is the
// empty object `{}` and it has no outcome to read.

import Foundation

/// Tells an envelope-only reply state from one that carries an outcome.
enum LaneEnvelopeState {
    /// Whether `state` is the empty JSON object `{}`.
    static func isEmpty(_ state: Data) -> Bool {
        (try? JSONSerialization.jsonObject(with: state) as? [String: Any])?.isEmpty == true
    }
}
