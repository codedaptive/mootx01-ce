// The production snapshot provider's row filter and projection.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension AriaV2MemoryListProductionSnapshotProvider {
    func project(
        _ record: LocusInventorySnapshotDrawer,
        wing requestedWing: String,
        room requestedRoom: String?,
        filter: String?,
        window: AriaV2EventWindow.Window?
    ) throws -> AriaV2MemoryListRow? {
        let drawer = record.drawer
        // A row whose event happened outside the call's window is not listed.
        if let window, !window.contains(drawer.eventTime) { return nil }
        // Capture provenance is immutable and independently sensitivity-tagged.
        // The fail-closed decode reads an undeclared raw as secret, where the
        // neutral `drawer.sensitivity` accessor would read it as normal.
        guard [.normal, .elevated].contains(Sensitivity.failClosed(provenance: drawer.provenance)) else {
            return nil
        }
        guard let memoryID = UUID(uuidString: drawer.id) else {
            throw AriaV2MemoryListProductionSnapshotError.invalidMemoryID
        }
        // This is the established memory-list posture. It is intentionally
        // independent of any grant: restricted and secret rows never cross
        // this bulk-export endpoint.
        guard drawer.tombstonedAt == nil,
              !drawer.isKnewPast,
              !drawer.isTerminal,
              drawer.adjectiveSensitivity.isBulkExportable,
              record.ancestry.count == 3 else {
            return nil
        }
        let wing = record.ancestry[1]
        let room = record.ancestry[2]
        guard wing.displayName == requestedWing,
              requestedRoom == nil || room.displayName == requestedRoom else {
            return nil
        }
        // Each named filter narrows the rows and nothing else. 'exportable' is
        // the public adjective alone, the same test search's filter applies;
        // the bulk-export posture above already gates every row.
        switch filter {
        case nil:
            break
        case "missing_subject":
            guard drawer.subject == nil else { return nil }
        case "exportable":
            guard drawer.exportability == .public_ else { return nil }
        default:
            return nil
        }

        let ancestry = Array(record.ancestry.dropFirst())
        var projection: [String: JSONValue] = [
            "fetch": .object([
                "tool": .string("moot_memory_get"),
                "arguments": .object([
                    "memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(memoryID)),
                ]),
            ]),
        ]
        // Every list row carries when its event happened.
        projection["event_time"] = .string(ResultComposer.iso8601(drawer.eventTime))
        if filter != "missing_subject" {
            projection["provenance"] = .string(canonicalProvenance(drawer.sourceType))
            if let subject = drawer.subject {
                projection["subject"] = .string(AriaV2Envelope.compactText(subject))
            }
        }
        return .init(
            memoryID: memoryID,
            eventTime: drawer.eventTime,
            ancestryIDs: ancestry.map(\.id),
            ancestryNames: ancestry.map(\.displayName),
            eligibilityState: "current",
            visibilityState: "bulk_exportable",
            projection: projection
        )
    }

    private func canonicalProvenance(_ sourceType: SourceType) -> String {
        switch sourceType {
        case .user: return "user"
        case .observed: return "observed"
        case .imported: return "imported"
        case .canonical: return "canonical"
        case .derived: return "derived"
        case .federationAggregate: return "federation_aggregate"
        case .tierAggregate: return "tier_aggregate"
        case .pairedEstate: return "paired_estate"
        case .ambient: return "ambient"
        case .actuator: return "actuator"
        }
    }
}
