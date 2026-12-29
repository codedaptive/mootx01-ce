// AriaV2RecallLensOutcome.swift — a typed recall or lens outcome.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

public struct AriaV2RecallLensOutcome: Sendable, Equatable {
    public let data: JSONValue
    public let compactText: String
    /// Operation-owned envelope `meta` entries, merged beside the service's
    /// own (`moot_recall_composed` reports its per-stage counts as
    /// `meta.composed`). Empty for every other operation.
    public let meta: [String: JSONValue]
    /// An outcome; `meta` adds operation-owned envelope meta entries.
    public init(data: JSONValue, compactText: String, meta: [String: JSONValue] = [:]) {
        self.data = data; self.compactText = compactText; self.meta = meta
    }
}
