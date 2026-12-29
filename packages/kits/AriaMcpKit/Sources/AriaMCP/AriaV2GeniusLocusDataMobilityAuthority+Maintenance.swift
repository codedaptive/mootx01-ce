import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit
import ServingLib

/// The derived-signal maintenance of a reindex or an import: the sources it
/// rebuilds, the import tail, and the receipt recorded in the estate meta.
extension AriaV2GeniusLocusDataMobilityAuthority {
    /// The live drawers at elevated or below that the reindex and import
    /// derived-signal pass rebuilds. The pass serves no drawer to the caller,
    /// so it is not a read: it reads at elevated whatever grant is live and
    /// writes no read-under-grant audit row.
    func maintenanceSources() async throws -> [Drawer] {
        try await kit.allDrawers(in: handle).filter {
            $0.tombstonedAt == nil && !$0.isKnewPast && !$0.isTerminal
                && $0.adjectiveSensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue
        }
    }

    func maintenanceRevision(_ drawer: Drawer) -> [String] {
        [drawer.content, drawer.parentNodeId, String(drawer.adjectiveBitmap),
         String(drawer.operationalBitmap), drawer.subject ?? ""]
    }

    /// The derived-signal lanes a `moot_reindex` runs for its `lanes` argument
    /// (`all` or `dense`): wing LSA is the dense lane and runs only while wing
    /// LSA is enabled, the lexicon belongs to `all` alone.
    static func reindexKitLanes(_ lanes: String, wingLSAEnabled: Bool) -> [String] {
        if lanes == "dense" { return wingLSAEnabled ? ["lsa"] : [] }
        return wingLSAEnabled ? ["lsa", "lexicon"] : ["lexicon"]
    }

    func importTail(topics: String, sourceIDs: () async throws -> [String])
        async -> (DerivedSignalRebuildReport, failure: String?) {
        var maintenance = DerivedSignalRebuildReport()
        var failure: String?
        do {
            maintenance = try await kit.rebuildDerivedSignals(handle: handle, sourceIDs: try await sourceIDs(),
                lanes: GeniusLocusKit.wingLSAEnabled ? ["lsa", "lexicon"] : ["lexicon"], topicsNow: topics == "now",
                lexiconBuildLimit: GeniusLocusKit.importTailLexiconBuildLimit, now: now)
        } catch {
            maintenance.completed = false
            failure = String(describing: error)
            Logging.stderr.log("[aria-mcp] import derived-signal tail did not run: \(String(describing: error))")
        }
        for owed in maintenance.owedSignals {
            Logging.stderr.log("[aria-mcp] import derived signal owed: \(owed.lane) \(owed.scopeID) (\(owed.reason))")
        }
        await recordMaintenance(maintenance, failure: failure, scope: "import", lanes: "all", topics: topics)
        return (maintenance, failure)
    }

    func maintenanceData(_ report: DerivedSignalRebuildReport, failure: String? = nil, scope: String,
                                 lanes: String, topics: String) -> JSONValue {
        var data: [String: JSONValue] = [
            "scope": .string(scope), "lanes": .string(lanes), "topics": .string(topics),
            "completed": .bool(report.completed),
            "touched_wings": .array(report.touchedWings.map(JSONValue.string)),
            "touched_wing_count": .integer(Int64(report.touchedWings.count)),
            "rebuilt_wings": .array(report.rebuiltWings.map(JSONValue.string)),
            "rebuilt_wing_count": .integer(Int64(report.rebuiltWings.count)),
            "lexicon_wings": .array(report.lexiconWings.map(JSONValue.string)),
            "lexicon_wing_count": .integer(Int64(report.lexiconWings.count)),
            "topic_rooms": .array(report.topicRooms.map(JSONValue.string)),
            "topic_room_count": .integer(Int64(report.topicRooms.count)),
            "owed_topic_rooms": .array(report.owedTopicRooms.map(JSONValue.string)),
            "owed_topic_room_count": .integer(Int64(report.owedTopicRooms.count)),
            "owed_signals": .array(report.owedSignals.map { owed in
                .object(["scope_id": .string(owed.scopeID), "lane": .string(owed.lane), "reason": .string(owed.reason)])
            }),
            "owed_signal_count": .integer(Int64(report.owedSignals.count)),
        ]
        if let failure { data["failure"] = .string(failure) }
        // Wing LSA is switched off (GeniusLocusKit.wingLSAEnabled): no receipt
        // carries wing LSA work, and the receipt says so.
        if !GeniusLocusKit.wingLSAEnabled { data["lsa_lane"] = .string("disabled") }
        return .object(data)
    }

    func recordMaintenance(_ report: DerivedSignalRebuildReport, failure: String? = nil, scope: String,
                                   lanes: String, topics: String) async {
        guard let bytes = try? maintenanceData(report, failure: failure, scope: scope, lanes: lanes, topics: topics).encoded(),
              let value = String(data: bytes, encoding: .utf8) else { return }
        try? await kit.setMeta(in: handle, key: AriaV2MaintenanceReceipt.metaKey, value: value)
    }
}
