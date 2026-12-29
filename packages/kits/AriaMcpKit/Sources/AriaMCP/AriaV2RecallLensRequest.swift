// AriaV2RecallLensRequest.swift — AriaV2RecallLensRequest: stored properties and the admission decode. The init
// stays in the type body so Swift synthesizes no memberwise init beside it.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

public struct AriaV2RecallLensRequest: Sendable, Equatable {
    public let operation: AriaV2RecallLensOperation
    public let arguments: [String: JSONValue]
    public let estateID: UUID?
    public let selectedSignal: SignalSelector?

    public init(tool: String, arguments value: JSONValue) throws {
        guard let operation = AriaV2RecallLensOperation(rawValue: tool) else {
            throw AriaV2InvalidArgument(path: "tool", message: "Unsupported recall or lens tool '\(tool)'.").jsonRPCError
        }
        let schema = Self.schemas[operation]!
        let decoder = try AriaV2ArgumentDecoder(value, allowedKeys: Set(schema.keys.keys))
        var canonical = decoder.arguments
        for (key, kind) in schema.keys {
            if schema.required.contains(key), !decoder.has(key) {
                throw AriaV2InvalidArgument(path: key, message: "Missing required argument '\(key)'.").jsonRPCError
            }
            guard decoder.has(key) else { continue }
            switch kind {
            case .string:
                _ = try decoder.optionalString(key)
            case .boolean:
                _ = try decoder.optionalBoolean(key)
            case .positiveInteger:
                guard let integer = try decoder.optionalInteger(key), integer >= 1 else {
                    throw AriaV2InvalidArgument(path: key, message: "Argument '\(key)' must be an integer at least 1.").jsonRPCError
                }
            case .positiveIntegerOrString:
                if let integer = canonical[key]?.integerValue, integer >= 1 { break }
                guard let raw = canonical[key]?.stringValue, Int(raw).map({ $0 >= 1 }) == true else {
                    throw AriaV2InvalidArgument(path: key, message: "Argument '\(key)' must be an integer at least 1.").jsonRPCError
                }
            case .booleanOrString:
                if canonical[key]?.boolValue != nil { break }
                guard let raw = canonical[key]?.stringValue, Bool(raw) != nil else {
                    throw AriaV2InvalidArgument(path: key, message: "Argument '\(key)' must be a boolean.").jsonRPCError
                }
            case .uuid:
                let uuid = try decoder.optionalUUID(key)!
                canonical[key] = .string(AriaV2ArgumentDecoder.canonicalUUID(uuid))
            case .array:
                guard canonical[key]?.arrayValue != nil else { throw Self.invalid(key, "array") }
            case .object:
                guard canonical[key]?.objectValue != nil else { throw Self.invalid(key, "object") }
            }
        }
        // Validate the mode enum for moot_lens_partial_cue at decode time so
        // an unknown value produces a -32602 INVALID_PARAMS transport fault rather
        // than an isError:true result from the lower.
        // The path renders as JSONPath ("$.mode") (AriaV2InvalidArgument.jsonPath).
        if operation == .lensPartialCue, let rawMode = canonical["mode"]?.stringValue {
            switch rawMode {
            case "feelsLike", "aboutThis", "fromThen": break
            default:
                throw AriaV2InvalidArgument(
                    path: "mode",
                    message: "Argument 'mode' must be one of: feelsLike, aboutThis, fromThen.",
                    allowed: ["feelsLike", "aboutThis", "fromThen"],
                    correction: "Use \"feelsLike\", \"aboutThis\", or \"fromThen\"."
                ).jsonRPCError
            }
        }
        // moot_recall_temporal's from / to are caller instants: checked here,
        // at decode, so a bad bound is the -32602 JSON-RPC error
        // (an execution-time throw would render as a refusal). The recall arm
        // normalizes the same values with the same function.
        if operation == .recallTemporal {
            _ = try Self.temporalBound(canonical["from"]?.stringValue, key: "from")
            _ = try Self.temporalBound(canonical["to"]?.stringValue, key: "to")
        }
        // The composed door's nested grammar is decoded in full at admission,
        // so a bad slot is an invalid-params fault naming its path, as every
        // other argument is. The run decodes the same object again.
        if operation == .recallComposed {
            _ = try AriaV2ComposedRecallArguments.config(canonical)
        }
        var selectedSignal: SignalSelector?
        if operation == .recallShaped {
            // Room names repeat across wings, so a room alone names no single
            // place: `room` is admitted only beside the `wing` it sits in.
            if let room = canonical["room"]?.stringValue {
                guard !room.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                    throw AriaV2InvalidArgument(path: "room", message: "Argument 'room' must not be empty.").jsonRPCError
                }
                guard canonical["wing"]?.stringValue != nil else {
                    throw AriaV2InvalidArgument(
                        path: "room",
                        message: "Argument 'room' requires 'wing': room names repeat across wings.",
                        correction: "Pass the wing the room sits in as 'wing'.").jsonRPCError
                }
            }
            if let expansion = canonical["expand"]?.stringValue {
                guard expansion == "lexicon" else {
                    throw AriaV2InvalidArgument(path: "expand", message: "Expansion must be 'lexicon'.").jsonRPCError
                }
                guard canonical["wing_id"]?.stringValue != nil else {
                    throw AriaV2InvalidArgument(path: "wing_id", message: "Lexicon expansion requires a wing UUID.").jsonRPCError
                }
                guard canonical["signal"] == nil else {
                    throw AriaV2InvalidArgument(path: "expand", message: "Expansion cannot accompany an independent signal read.").jsonRPCError
                }
            }
            if let signal = canonical["signal"] {
                if canonical["preset"] != nil {
                    throw AriaV2InvalidArgument(path: "preset", message: "An explicit signal cannot accompany a preset.").jsonRPCError
                }
                guard canonical["mode"]?.stringValue == "only" else {
                    throw AriaV2InvalidArgument(path: "mode", message: "An explicit signal requires mode 'only'.", allowed: ["only"]).jsonRPCError
                }
                guard canonical["query"]?.stringValue?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == false else {
                    throw AriaV2InvalidArgument(path: "query", message: "An explicit signal requires a nonempty query.").jsonRPCError
                }
                if let frontier = canonical["frontier_k"]?.integerValue, frontier > 256 {
                    throw AriaV2InvalidArgument(path: "frontier_k", message: "A selected signal's candidate budget must be at most 256.").jsonRPCError
                }
                if let limit = canonical["limit"]?.integerValue, limit > 256 {
                    throw AriaV2InvalidArgument(path: "limit", message: "A selected signal's result limit must be at most 256.").jsonRPCError
                }
                selectedSignal = try Self.decodeSignal(signal)
            } else if canonical["mode"] != nil {
                throw AriaV2InvalidArgument(path: "mode", message: "Argument 'mode' requires an explicit signal.").jsonRPCError
            }
        }
        self.selectedSignal = selectedSignal
        self.operation = operation
        self.arguments = canonical
        self.estateID = try decoder.optionalUUID("estate_id")
    }

    enum Kind { case string, boolean, positiveInteger, positiveIntegerOrString, booleanOrString, uuid, array, object }
    struct Schema { let required: Set<String>; let keys: [String: Kind] }
}
