// AriaV2GeniusLocusRecallLensAuthority+Helpers.swift — the recall filters, shaped place and discrimination signals.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

extension AriaV2GeniusLocusRecallLensAuthority {
    /// `moot_recall_shaped`'s place: `base` narrowed to `wing`, and to `room`
    /// inside it when one is named. Room names repeat across wings, so a room
    /// is only ever applied with its wing (the request decoder refuses a room
    /// without one); the result is one flat `.all` so the lanes that read a
    /// named scope (`namesWingScope`) see both predicates.
    static func shapedPlace(_ base: LocusKit.Filter, _ a: [String: JSONValue]) -> LocusKit.Filter {
        guard let wing = a["wing"]?.stringValue else { return base }
        guard let room = a["room"]?.stringValue else { return .all([base, .inWing(wing)]) }
        return .all([base, .inWing(wing), .inRoom(room)])
    }

    /// The recall verbs' base filter: the caller's named filter ANDed with the
    /// call's start_date / end_date window, so every recall
    /// verb applies the window before its fetch.
    func filter(_ raw: String?) async throws -> LocusKit.Filter {
        let named: LocusKit.Filter
        switch raw {
        case nil, "currentlyBelieve": named = .currentlyBelieve
        case "unconfirmed": named = .unconfirmed
        case "userConfirmed": named = .userConfirmed
        case "exportable": named = .exportable
        case "contained": named = .contained
        case .some(let value):
            throw AriaV2InvalidArgument(path: "filter", message: "Unknown filter '\(AriaV2InvalidArgument.echo(value))'.").jsonRPCError
        }
        return try await AriaV2EventWindow.apply(named)
    }

    func discrimination(_ scores: [Double]) -> ControlSignals {
        let value: String? = switch RecallDiscrimination.classify(scores) {
        case .low: "low"
        case .medium: "medium"
        case .high, .notFound, .single: nil
        }
        return .init(discrimination: value)
    }

    func distilledDiscrimination(_ level: DistilledDiscriminationLevel) -> ControlSignals {
        let value: String? = switch level {
        case .low: "low"
        case .medium: "medium"
        case .high, .single: nil
        }
        return .init(discrimination: value)
    }
}
