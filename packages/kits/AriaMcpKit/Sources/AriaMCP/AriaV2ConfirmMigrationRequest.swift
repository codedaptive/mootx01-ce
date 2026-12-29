// AriaV2ConfirmMigrationRequest.swift — the moot_migration_confirm request.

import AriaMCPWire
import Foundation
import ServingLib

/// `moot_migration_confirm`. With a winner it promotes that branch and
/// discards the named losers. Without one it is a discard-only confirmation:
/// it releases the named branches, which must be disqualified, and promotes
/// nothing. A call that names neither a winner nor a discard id is refused at
/// decode.
public struct AriaV2ConfirmMigrationRequest: Sendable, Equatable {
    /// The branch to promote, or nil for a discard-only confirmation.
    public let winnerBranchID: UUID?
    public let discardBranchIDs: [UUID]
    public let estateID: UUID?
    /// The caller's argument object, for the reply's confirmation builder.
    let arguments: JSONValue

    public init(arguments: JSONValue) throws {
        self.arguments = arguments
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["winner_branch_id", "discard_branch_ids", "estate_id"])
        winnerBranchID = try decoder.optionalUUID("winner_branch_id")
        if let raw = decoder.arguments["discard_branch_ids"] {
            guard let values = raw.arrayValue else {
                throw AriaV2InvalidArgument(path: "discard_branch_ids", message: "Argument 'discard_branch_ids' must be an array of UUIDs.").jsonRPCError
            }
            discardBranchIDs = try values.enumerated().map { index, value in
                guard let string = value.stringValue, let id = UUID(uuidString: string) else {
                    throw AriaV2InvalidArgument(path: "discard_branch_ids[\(index)]", message: "Each discard branch id must be a UUID.").jsonRPCError
                }
                return id
            }
        } else {
            discardBranchIDs = []
        }
        // With no winner the call's only effect is the discard list, so an
        // empty list leaves nothing to do and is refused before any lookup.
        if winnerBranchID == nil && discardBranchIDs.isEmpty {
            throw AriaV2InvalidArgument(path: "discard_branch_ids", message: "Argument 'discard_branch_ids' must be a non-empty array of UUIDs when 'winner_branch_id' is omitted.").jsonRPCError
        }
        estateID = try decoder.optionalUUID("estate_id")
    }
}
