// The v2 mutation `moot_erase_memory` and its outcome vocabulary.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func erase(_ request: AriaV2EraseMemoryRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        do {
            // Identity only: the caller's unlock goes down to the storage
            // tombstone, which reads each record's tier, read up, inside its
            // own transaction. A record above the unlock is skipped and
            // counted, never a not-found refusal (LOCUSKIT_SPEC § B-8c). The
            // exportable-only posture goes down with it: a
            // non-public target is absent here (identifiedDrawer), and a
            // non-public lineage sibling is skipped and counted by the storage
            // tombstone, never named. An absent id is still memory_not_found.
            let storedID = try await identifiedDrawer(request.memoryID).id
            let expungeOutcome = try await kit.expunge(handle, .init(
                rowID: storedID,
                reason: request.reason ?? "",
                confirmation: request.confirmation,
                sensitivityCeiling: context.maximumSensitivity,
                exportableOnly: context.exportableOnly
            ), now: context.now())
            // D1: a partial tombstone is a COMPLETED operation with a partial verdict,
            // not a failure. isError stays false — the rows that were tombstoned ARE gone.
            // The outcome field is a closed vocabulary (eraseOutcome) so the caller
            // can branch without parsing the text. D8: ids lowercased.
            let refusedIDs = expungeOutcome.refusedSiblingIDs.map { $0.lowercased() }
            let outcome = Self.eraseOutcome(
                refused: refusedIDs.count, skipped: expungeOutcome.skippedAboveUnlock,
                notExportable: expungeOutcome.skippedNotExportable,
                tombstoned: expungeOutcome.tombstonedCount)
            let reply = AriaV2MemoryMutationConfirmation.erase(
                arguments: .object(["memory_id": .string(id(request.memoryID)), "confirmation": .bool(request.confirmation)]),
                server: .object([
                    "memory_id": .string(id(request.memoryID)),
                    "outcome": .string(outcome),
                    "refused_sibling_memory_ids": .array(refusedIDs.map { .string($0) }),
                    "skipped": .integer(Int64(expungeOutcome.skippedAboveUnlock)),
                    "not_exportable": .integer(Int64(expungeOutcome.skippedNotExportable)),
                    "tombstoned": .integer(Int64(expungeOutcome.tombstonedCount)),
                ]))
            // The counts ride in the envelope meta; data carries the outcome.
            return success(tool: "moot_erase_memory", reply, meta: [
                "tombstonedCount": .integer(Int64(expungeOutcome.tombstonedCount)),
                "skippedAboveUnlock": .integer(Int64(expungeOutcome.skippedAboveUnlock)),
                "skippedNotExportable": .integer(Int64(expungeOutcome.skippedNotExportable)),
            ])
        } catch is MemoryNotFoundError {
            return notFoundRefusal("moot_erase_memory")
        } catch VerbError.everAcceptedRefused {
            // S-3 protects the row: a memory that was ever
            // accepted is never erased on an agent's confirmation. GLK hands
            // the refusal over as a type, so nothing here reads its text. It is
            // a stated reason the caller can act on, so it is a gate refusal
            // naming the owner path, not "unavailable". The storage tombstone
            // checks the caller's unlock before S-3, so this refusal only ever
            // names a row the caller can read.
            return AriaV2Envelope.refusal(tool: "moot_erase_memory", error: .init(
                code: "gate_refused", message: ToolDispatcher.everAcceptedEraseMessage, retryable: false))
        } catch { return refusal("moot_erase_memory", verb: "erase", error: error) }
    }

    /// The closed `outcome` vocabulary of a tombstone reply
    /// (`moot_erase_memory`):
    /// `nothing_tombstoned` when nothing was tombstoned (the target itself
    /// was skipped: above the caller's unlock, or not public to an
    /// exportable-only caller); `tombstoned_partially` when the target was
    /// tombstoned but a sibling was refused or skipped; `tombstoned` when the
    /// whole lineage within reach was tombstoned. The counts stay in meta.
    static func eraseOutcome(refused: Int, skipped: Int, notExportable: Int, tombstoned: Int) -> String {
        if tombstoned == 0 { return "nothing_tombstoned" }
        if refused == 0 && skipped == 0 && notExportable == 0 { return "tombstoned" }
        return "tombstoned_partially"
    }
}
