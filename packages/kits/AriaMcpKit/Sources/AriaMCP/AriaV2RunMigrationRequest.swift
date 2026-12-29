// AriaV2RunMigrationRequest.swift — the moot_migration_run request.

import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2RunMigrationRequest: Sendable, Equatable {
    public let corpusName: String
    public let entries: [AriaV2MigrationEntry]
    public let plans: [AriaV2MigrationPlan]
    public let estateID: UUID?
    /// The caller's argument object, for the reply's confirmation builder.
    let arguments: JSONValue

    public init(arguments: JSONValue) throws {
        self.arguments = arguments
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["corpusName", "entries", "plans", "estate_id"])
        corpusName = try decoder.requireString("corpusName")
        guard let rawEntries = decoder.arguments["entries"]?.arrayValue else {
            throw AriaV2InvalidArgument(path: "entries", message: "Argument 'entries' must be an array.").jsonRPCError
        }
        guard let rawPlans = decoder.arguments["plans"]?.arrayValue else {
            throw AriaV2InvalidArgument(path: "plans", message: "Argument 'plans' must be an array.").jsonRPCError
        }
        entries = try rawEntries.enumerated().map { try AriaV2MigrationEntry(value: $1, path: "$.entries[\($0)]") }
        plans = try rawPlans.enumerated().map { try AriaV2MigrationPlan(value: $1, path: "$.plans[\($0)]") }
        estateID = try decoder.optionalUUID("estate_id")
    }
}
