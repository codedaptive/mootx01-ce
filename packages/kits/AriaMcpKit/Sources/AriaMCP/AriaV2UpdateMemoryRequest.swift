// The strict decoded request of `moot_update_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

/// Strict request for the lower `Estate.mutate` authority. The v2 service
/// accepts only mutations that have a source-faithful lower implementation;
/// content and event-time replacement need their own lower verbs before they
/// can become executable here.
public struct AriaV2UpdateMemoryRequest: Sendable {
    public let memoryID: UUID
    public let mutation: String
    public let subject: String?
    public let sensitivity: AriaV2MemorySensitivity?
    public let exportability: AriaV2MemoryExportability?
    public let note: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "memory_id", "mutation", "subject", "sensitivity", "exportability", "note", "estate_id",
        ])
        memoryID = try decoder.requireUUID("memory_id")
        mutation = try decoder.requireString("mutation")
        subject = try decoder.optionalString("subject")
        sensitivity = try decoder.optionalString("sensitivity").map {
            try Self.enumValue($0, path: "sensitivity", type: AriaV2MemorySensitivity.self)
        }
        exportability = try decoder.optionalString("exportability").map {
            try Self.enumValue($0, path: "exportability", type: AriaV2MemoryExportability.self)
        }
        note = try decoder.optionalString("note")
        estateID = try decoder.optionalUUID("estate_id")
        try validatePayloadFields()
        try _ = lowerKind()
    }

    func lowerKind() throws -> MutationKind {
        switch mutation {
        case "confirm": return .confirm
        case "reject": return .reject
        case "contest": return .contest
        case "resolve": return .resolve
        case "supersede": return .supersede
        case "revive": return .revive
        case "accept": return .accept
        case "set_subject":
            guard let subject else { throw Self.missing("subject", for: mutation) }
            return .setSubject(try Self.subject(subject))
        case "correct_sensitivity":
            guard let sensitivity else { throw Self.missing("sensitivity", for: mutation) }
            return .correctSensitivity(sensitivity.locusValue)
        case "correct_exportability":
            guard let exportability else { throw Self.missing("exportability", for: mutation) }
            return .correctExportability(exportability.locusValue)
        default:
            throw AriaV2InvalidArgument(
                path: "mutation",
                message: "Unsupported mutation '\(AriaV2InvalidArgument.echo(mutation))'.",
                allowed: ["accept", "confirm", "contest", "correct_exportability", "correct_sensitivity", "reject", "resolve", "revive", "set_subject", "supersede"],
                correction: "use one of the documented mutation values"
            ).jsonRPCError
        }
    }

    private func validatePayloadFields() throws {
        if subject != nil && mutation != "set_subject" {
            throw Self.onlyValid("subject", for: "set_subject")
        }
        if sensitivity != nil && mutation != "correct_sensitivity" {
            throw Self.onlyValid("sensitivity", for: "correct_sensitivity")
        }
        if exportability != nil && mutation != "correct_exportability" {
            throw Self.onlyValid("exportability", for: "correct_exportability")
        }
        if note != nil && mutation == "confirm" {
            throw AriaV2InvalidArgument(
                path: "note",
                message: "'note' is not accepted for mutation 'confirm' because the lower confirmation verb does not persist it."
            ).jsonRPCError
        }
    }
}
