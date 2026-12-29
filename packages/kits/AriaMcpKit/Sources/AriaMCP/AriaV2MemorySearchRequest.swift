// The strict decoded request of `moot_memory_search`: its fields, limits and
// its one validating decoder. The file runs past 150 lines on purpose: the
// decoder stays in the type body because declaring it in an extension would make
// Swift synthesize a memberwise initializer, a second, unvalidated way to build
// the request.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

public struct AriaV2MemorySearchRequest: Sendable, Equatable {
    public static let defaultLimit = 20
    public static let maximumLimit = 500

    public let query: String?
    public let near: UUID?
    public let limit: Int
    // Filter-style arguments: validated at decode; raw strings stored to preserve Equatable.
    public let filter: String?
    public let wing: String?
    public let mediaType: String?
    public let door: String?
    public let scoringKey: String?
    // ordering defaults to "byEventTimeDesc"; "byRelevanceDesc" is a compatibility
    // spelling routed to the scored recall path at the ARIA boundary.
    public let ordering: String
    public let frontierK: Int64?
    /// The Ranker formula this search selects (a `RecallFormula` name: the
    /// Shape names the calculation), or nil to let the estate manifest
    /// (`recall_formula`) and then the scoring strategy decide. Validated at
    /// decode; an unknown name returns -32602 INVALID_PARAMS.
    public let formula: String?
    /// Parameter overrides for `formula` (`formula_params`, an object of
    /// numbers), applied over the formula's defaults and the manifest's
    /// `recall_formula_params`. Empty when absent.
    public let formulaParameters: [String: Float]
    public let explain: Bool
    /// Validated at decode; unknown values return -32602 INVALID_PARAMS.
    public let answer: PackagerAnswerMode
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "query", "near", "limit", "filter", "wing", "media_type", "explain", "door",
            "scoring", "ordering", "frontier_k", "formula", "formula_params", "answer", "estate_id",
        ])
        let selected = try decoder.requireExactlyOne(of: ["query", "near"])
        if selected == "query" {
            query = try AriaV2FileMemoryRequest.nonEmpty(try decoder.requireString("query"), path: "query")
            near = nil
        } else {
            query = nil
            near = try decoder.requireUUID("near")
        }
        if let rawLimit = try decoder.optionalInteger("limit") {
            guard rawLimit >= 1, rawLimit <= Int64(Self.maximumLimit) else {
                throw AriaV2FileMemoryRequest.invalid(path: "limit", message: "Argument 'limit' must be between 1 and \(Self.maximumLimit).")
            }
            limit = Int(rawLimit)
        } else {
            limit = Self.defaultLimit
        }
        // answer: validate at decode; unknown values fail closed — never silently coerce
        // a typo to "never". PackagerAnswerMode.init(rawValue:) returns nil on unknown strings.
        let rawAnswer = try decoder.optionalString("answer") ?? PackagerAnswerMode.never.rawValue
        guard let answerMode = PackagerAnswerMode(rawValue: rawAnswer) else {
            throw AriaV2FileMemoryRequest.invalid(
                path: "answer",
                message: "Unknown answer: \(AriaV2InvalidArgument.echo(rawAnswer)). Valid: never, always, auto"
            )
        }
        answer = answerMode
        // filter: validate against known values; fail closed on unknown strings.
        // formula / formula_params: the Shape names the calculation. The name
        // must be a formula the Ranker library carries; the parameters an
        // object of numbers (anything else fails closed, never coerced).
        if let rawFormula = try decoder.optionalString("formula") {
            guard RecallFormula(rawValue: rawFormula) != nil else {
                throw AriaV2FileMemoryRequest.invalid(
                    path: "formula",
                    message: "Unknown formula: \(AriaV2InvalidArgument.echo(rawFormula)). Valid: "
                        + RecallFormula.allCases.map(\.rawValue).joined(separator: ", "))
            }
            formula = rawFormula
        } else {
            formula = nil
        }
        var parameters: [String: Float] = [:]
        if let rawParameters = arguments.objectValue?["formula_params"] {
            guard let object = rawParameters.objectValue else {
                throw AriaV2FileMemoryRequest.invalid(
                    path: "formula_params", message: "Argument 'formula_params' must be an object of numbers.")
            }
            for (key, value) in object {
                switch value {
                case .integer(let i): parameters[key] = Float(i)
                case .double(let d): parameters[key] = Float(d)
                default:
                    throw AriaV2FileMemoryRequest.invalid(
                        path: "formula_params", message: "Argument 'formula_params.\(AriaV2InvalidArgument.echo(key))' must be a number.")
                }
            }
        }
        formulaParameters = parameters
        let rawFilter = try decoder.optionalString("filter")
        if let f = rawFilter {
            let valid = ["unconfirmed", "userConfirmed", "exportable", "contained", "pinned"]
            guard valid.contains(f) else {
                throw AriaV2FileMemoryRequest.invalid(
                    path: "filter",
                    message: "Unknown filter: \(AriaV2InvalidArgument.echo(f)). Valid: \(valid.joined(separator: ", "))"
                )
            }
        }
        filter = rawFilter
        // wing: no accept-list — any estate wing name is valid.
        wing = try decoder.optionalString("wing")
        // media_type: constrain to known capture types; unknown values fail closed.
        let rawMediaType = try decoder.optionalString("media_type")
        if let mt = rawMediaType {
            guard ["voice", "image"].contains(mt) else {
                throw AriaV2FileMemoryRequest.invalid(
                    path: "media_type",
                    message: "Unknown media_type: \(AriaV2InvalidArgument.echo(mt)). Valid: voice, image"
                )
            }
        }
        mediaType = rawMediaType
        // door: 'guess' reads A1 DoorManifest; known scoring rawValues bypass it.
        // Reserved names ('hedge', 'thorough') and any unknown string fail closed.
        let rawDoor = try decoder.optionalString("door")
        if let d = rawDoor {
            let valid = ["guess", "raw", "rrf", "matrixAware", "discriminative"]
            guard valid.contains(d) else {
                throw AriaV2FileMemoryRequest.invalid(
                    path: "door",
                    message: "Unknown door: \(AriaV2InvalidArgument.echo(d)). Valid: guess, raw, rrf, matrixAware, discriminative"
                )
            }
        }
        door = rawDoor
        // scoring: explicit override when door is absent; fail closed on unknown values.
        let rawScoringKey = try decoder.optionalString("scoring")
        if let s = rawScoringKey {
            guard GLKRecallScoring(rawValue: s) != nil else {
                throw AriaV2FileMemoryRequest.invalid(
                    path: "scoring",
                    message: "Unknown scoring: \(AriaV2InvalidArgument.echo(s)). Valid: raw, rrf, matrixAware, discriminative"
                )
            }
        }
        scoringKey = rawScoringKey
        // ordering: accept-list includes 'byRelevanceDesc' as a compatibility spelling.
        let rawOrdering = try decoder.optionalString("ordering") ?? "byEventTimeDesc"
        let validOrderings = ["byEventTimeDesc", "byEventTimeAsc", "byRoomAsc", "byRelevanceDesc"]
        guard validOrderings.contains(rawOrdering) else {
            throw AriaV2FileMemoryRequest.invalid(
                path: "ordering",
                message: "Unknown ordering: \(AriaV2InvalidArgument.echo(rawOrdering)). Valid: \(validOrderings.joined(separator: ", "))"
            )
        }
        ordering = rawOrdering
        // frontier_k: passed through to GLKRecallRequest without clamping here;
        // the GLK engine clamps to [frontierKFloor, frontierKCeiling] internally.
        frontierK = try decoder.optionalInteger("frontier_k")
        explain = try decoder.optionalBoolean("explain") ?? false
        estateID = try decoder.optionalUUID("estate_id")
    }
}
