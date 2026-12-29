import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit
import ServingLib

/// The vault status and reconcile outcomes.
extension AriaV2GeniusLocusDataMobilityAuthority {
    func vaultStatusOutcome(_ snapshot: VaultTools.VaultStatusSnapshot) -> AriaV2DataMobilityOutcome {
        var data: [String: JSONValue] = [
            "manifest_present": .bool(snapshot.manifest != nil),
            "path": .string(snapshot.path),
        ]
        if let manifest = snapshot.manifest {
            data["note_count"] = .integer(Int64(manifest.noteCount))
            data["last_export"] = .string(manifest.exportedAt)
        }
        return .init(data: .object(data), compactText: "Vault manifest status is available.")
    }

    func vaultReconcileOutcome(_ snapshot: VaultTools.VaultReconcileSnapshot) -> AriaV2DataMobilityOutcome {
        var data: [String: JSONValue] = [
            "added": .array(snapshot.added.map(JSONValue.string)),
            "modified": .array(snapshot.modified.map(JSONValue.string)),
            "deleted": .array(snapshot.deleted.map(JSONValue.string)),
            "candidates": .array(snapshot.candidates.map { candidate in
                .object([
                    "stable_source_key": .string(candidate.stableSourceKey),
                    "vault_path": .string(candidate.vaultPath),
                    "sha256": .string(candidate.sha256),
                ])
            }),
            "missing": .array(snapshot.missing.map(JSONValue.string)),
            "import_set_count": .integer(Int64(snapshot.importSetCount)),
            "candidate_count": .integer(Int64(snapshot.candidateCount)),
            "missing_count": .integer(Int64(snapshot.missing.count)),
            "applied": .bool(snapshot.applied),
        ]
        if let report = snapshot.importReport {
            data["import_report"] = .object([
                "drawers_written": .integer(Int64(report.drawersWritten)),
                "drawers_updated": .integer(Int64(report.drawersUpdated)),
                "items_skipped": .integer(Int64(report.itemsSkipped)),
                "tunnels_created": .integer(Int64(report.tunnelsCreated)),
                "fdc_classified": .integer(Int64(report.fdcClassified)),
                "fdc_unclassified": .integer(Int64(report.fdcUnclassified)),
                "drawers_skipped_unchanged": .integer(Int64(report.drawersSkippedUnchanged)),
                "drawers_skipped_tombstoned": .integer(Int64(report.drawersSkippedTombstoned)),
            ])
        }
        return .init(data: .object(data))
    }
}
