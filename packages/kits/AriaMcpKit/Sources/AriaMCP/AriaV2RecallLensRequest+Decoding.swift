// AriaV2RecallLensRequest+Decoding.swift — argument faults, temporal bounds and the selected-signal decode.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

extension AriaV2RecallLensRequest {
    static func invalid(_ key: String, _ expected: String) -> JSONRPCError {
        AriaV2InvalidArgument(path: key, message: "Argument '\(key)' must be an \(expected).").jsonRPCError
    }

    /// A `moot_recall_temporal` `from` / `to` bound, read against the caller
    /// instant accept set (`AriaV2Instant`) before temporal recall sees it.
    /// A date-only `YYYY-MM-DD` must be a real calendar day and passes
    /// through (recall expands it to the day's bound). An instant takes no
    /// fractional seconds (recall's window is second-resolution) and is
    /// handed down as `YYYY-MM-DDTHH:MM:SSZ` in UTC with its offset applied,
    /// the one instant shape CognitionKit's temporal recall reads. Anything
    /// else is refused at `$.from` / `$.to`.
    static func temporalBound(_ raw: String?, key: String) throws -> String? {
        guard let raw else { return nil }
        if raw.utf8.count == 10, AriaV2Instant.millis(raw + "T00:00:00Z", fraction: false) != nil {
            return raw
        }
        // The offset can carry an accepted instant across year 0000 or 9999
        // in UTC; temporal recall reads four-digit years only, so such a
        // bound is the caller's to fix, refused here rather than reaching
        // recall as an unavailable estate.
        if let millis = AriaV2Instant.millis(raw, fraction: false),
           (-62_167_219_200_000 ..< 253_402_300_800_000).contains(millis) {
            return AriaV2Instant.utcSecondString(millis: millis)
        }
        throw AriaV2InvalidArgument(
            path: key,
            message: "Argument '\(key)' must be an ISO-8601 date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ)."
        ).jsonRPCError
    }

    static func decodeSignal(_ value: JSONValue) throws -> SignalSelector {
        guard let object = value.objectValue else { throw invalid("signal", "object") }
        let fields: Set<String> = ["kind", "model", "scope"]
        // Byte-exact membership, first unknown field in UTF-8 byte order, as
        // Rust compares and names it (AriaV2ArgumentDecoder.undeclaredKeys).
        if let unknown = AriaV2ArgumentDecoder.undeclaredKeys(object.keys, declared: fields).first {
            throw AriaV2InvalidArgument(path: AriaV2InvalidArgument.jsonPathMember(unknown, of: "$.signal"), message: "Unknown signal field '\(AriaV2InvalidArgument.echo(unknown))'.").jsonRPCError
        }
        guard let rawKind = object["kind"]?.stringValue, let kind = SignalKind(rawValue: rawKind) else {
            throw AriaV2InvalidArgument(path: "signal.kind", message: "Signal kind must be dense, centroid, topic or lexicon.").jsonRPCError
        }
        guard let model = object["model"]?.stringValue, !model.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw AriaV2InvalidArgument(path: "signal.model", message: "Signal model must be a nonempty string.").jsonRPCError
        }
        guard let scope = object["scope"]?.objectValue, scope.count == 1 else {
            throw AriaV2InvalidArgument(path: "signal.scope", message: "Signal scope requires exactly one of estate, wing or room.").jsonRPCError
        }
        let selectedScope: SignalScope
        if scope["estate"] == .bool(true) {
            selectedScope = .estate
        } else if let wing = scope["wing"]?.stringValue, !wing.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            selectedScope = .wing(wing)
        } else if let room = scope["room"]?.stringValue, !room.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            selectedScope = .room(room)
        } else {
            throw AriaV2InvalidArgument(path: "signal.scope", message: "Use {estate:true}, {wing:<name-or-id>} or {room:<name-or-id>}.").jsonRPCError
        }
        return SignalSelector(kind: kind, model: model, scope: selectedScope)
    }
}
