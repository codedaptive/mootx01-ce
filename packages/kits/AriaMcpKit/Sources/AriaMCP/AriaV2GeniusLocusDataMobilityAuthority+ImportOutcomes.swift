import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit
import ServingLib

/// The palace and JSON import outcomes, and the encode speed a palace import
/// runs at.
extension AriaV2GeniusLocusDataMobilityAuthority {
    func encodeSpeed(_ mode: AriaV2DataMobilityRequest.ImportMode) -> EncodeSpeed {
        switch mode {
        case .foreground: return .foreground
        case .background: return .background
        }
    }

    func palaceOutcome(_ report: ImportReport, maintenance: DerivedSignalRebuildReport,
                               failure: String?, topics: String) -> AriaV2DataMobilityOutcome {
        .init(data: .object([
            "drawers_written": .integer(Int64(report.drawersWritten)),
            "drawers_updated": .integer(Int64(report.drawersUpdated)),
            "drawers_skipped_unchanged": .integer(Int64(report.drawersSkippedUnchanged)),
            "drawers_skipped_tombstoned": .integer(Int64(report.drawersSkippedTombstoned)),
            "drawers_skipped_partial_write": .integer(Int64(report.drawersSkippedPartialWrite)),
            "tunnels_created": .integer(Int64(report.tunnelsCreated)),
            "items_skipped": .integer(Int64(report.itemsSkipped)),
            "fdc_classified": .integer(Int64(report.fdcClassified)),
            "fdc_unclassified": .integer(Int64(report.fdcUnclassified)),
            "enqueued_for_encode": .integer(Int64(report.enqueuedForEncode)),
            "fields_dropped": .object(report.fieldsDropped.mapValues { .integer(Int64($0)) }),
            "maintenance": maintenanceData(maintenance, failure: failure, scope: "import", lanes: "all", topics: topics),
        ]))
    }

    func jsonOutcome(_ report: JsonImportReport, maintenance: DerivedSignalRebuildReport,
                             failure: String?, topics: String) -> AriaV2DataMobilityOutcome {
        let idMap = report.drawerIDByRecordID.mapValues { rawID in
            guard let id = UUID(uuidString: rawID) else { return JSONValue.string(rawID) }
            return .string(AriaV2ArgumentDecoder.canonicalUUID(id))
        }
        return .init(data: .object([
            "seed_name": .string(report.seedName),
            "drawers_written": .integer(Int64(report.drawersWritten)),
            "facts_written": .integer(Int64(report.factsWritten)),
            "tunnels_created": .integer(Int64(report.tunnelsCreated)),
            "enqueued_for_encode": .integer(Int64(report.enqueuedForEncode)),
            "subjects_provided": .integer(Int64(report.subjectsProvided)),
            "subjects_debt": .integer(Int64(report.subjectsDebt)),
            "seed_sha256": .string(report.seedSha256),
            "id_map": .object(idMap),
            "maintenance": maintenanceData(maintenance, failure: failure, scope: "import", lanes: "all", topics: topics),
        ]))
    }
}
