import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2EstateStatusData {
    var json: JSONValue {
        var value: [String: JSONValue] = [
            "estate_id": .string(estateID.uuidString.lowercased()),
            "estate_name": .string(estateName),
            "memory_count": .integer(Int64(memoryCount)),
            "fact_count": .integer(Int64(factCount)),
            "drains": .array(drains.map { $0.json }),
            "fdc_recalculation": .string(fdcRecalculation),
            "sync_state": .string(syncState),
            "subjects_bearing": .integer(Int64(subjectsBearing)),
            "subjects_eligible": .integer(Int64(subjectsEligible)),
            "signals": .array(signals.map(\.ariaJSON)),
            // A whole floor (0 or 1) goes in as an integer: JSONSerialization writes it
            // as `0` / `1` either way, and parses that text back as an integer, so the
            // trailing structured text block reads back equal to structuredContent.
            "fact_confidence_floor": Int64(exactly: factConfidenceFloor).map(JSONValue.integer) ?? .double(factConfidenceFloor),
            "encoders": .array(encoders.map { $0.json }),
            "fact_models": .array(factModels.map { $0.json }),
        ]
        // Omitted rather than zeroed when the count could not be read: a
        // fabricated zero would lie about the reward pipeline's depth.
        if let recallTraceCount { value["recall_trace_count"] = .integer(Int64(recallTraceCount)) }
        // Present only when a migration record exists, so an estate that never
        // ran detection keeps the response shape it always had.
        if let sharedContentMigration { value["shared_content_migration"] = sharedContentMigration.json }
        // Omitted entirely when no skew was detected — never an empty string,
        // never null.  Clients check for presence; absence means no skew.
        if let versionSkewAdvisory { value["version_skew"] = .string(versionSkewAdvisory) }
        // Omitted entirely when the provider is absent or returned nil.
        if let updateAdvisory { value["update_available"] = .string(updateAdvisory) }
        return .object(value)
    }
}
