// PreferenceSetCommand.swift
//
// `mootx01 preference set <key> <value>`.

import ArgumentParser
import Foundation
import ModelRuntimeKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite

// MARK: - preference set <key> on|off

struct PreferenceSetCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "set",
        abstract: "Set one estate preference. A switch takes effect immediately: every reader consults the key at fire time, so no daemon restart is needed. The fact_extraction rows (the three chain rows and the quality levels) take effect when the server next builds its fact extractor (its next start, or fact_extraction turned off and on)."
    )

    @Argument(help: "Preference key. One of: \(allowedKeyList).")
    var key: String

    @Argument(help: "New value: on or off (fact_extractor: nuextract or apple; fact_extraction.threshold_mode: bins or curves; fact_extraction.level.<kind>: 95, 90, 85, 80 or 75).")
    var value: String

    @Option(name: .long, help: "Estate to write: a registered name, or a pathname to attach a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        if key == RuntimeMemoryPreference.key {
            guard db == nil else { throw ValidationError("runtime memory budget is device-wide; omit --db") }
            guard let bytes = Int64(value), bytes > 0 else { throw ValidationError("memory budget must be a positive byte count") }
            try RuntimeMemoryPreference.write(bytes: bytes, directory: EstateCatalog.configurationDirectory)
            print("\(key) \(try RuntimeMemoryPreference.read(directory: EstateCatalog.configurationDirectory)!)")
            return
        }
        if key == FactExtractionSwitch.key {
            let enabled = try FactExtractionSwitch.enabled(parsing: value)
            let readBack = try await withOpenEstate(db: db) { kit, handle in
                try await FactExtractionSwitch.write(enabled: enabled, kit: kit, handle: handle, now: Date())
            }
            print(FactExtractionSwitch.line(enabled: readBack)); return
        }
        if key.hasPrefix("feature_preference.") || key.hasPrefix("device_execution.") {
            let raw = try await withOpenEstate(db: db) { kit, handle in
                try await kit.setWorkerPreferenceJSON(key: key, value: value, for: handle, now: Date())
                return try await kit.workerPreferenceJSON(key: key, for: handle)
            }
            print("\(key) \(raw ?? "default")"); return
        }
        if let entry = preferenceTableKeys.first(where: { $0.row.rawValue == key }) {
            // Checked before the estate is opened, so a refused value creates nothing.
            guard entry.values.contains(value) else {
                throw ValidationError("invalid value '\(value)' for '\(key)'; allowed: \(entry.values.joined(separator: ", "))")
            }
            let (key, value) = (self.key, self.value)
            let output = try await withOpenEstate(db: db) { kit, handle in
                try await preferenceTableRowOutput(key, value: value, table: try await kit.preferenceTable(for: handle), now: Date())
            }
            print(output ?? ""); return
        }
        if let kind = qualityLevelKind(key) {
            // Checked before the estate is opened, so a refused kind or level creates nothing.
            try validateQualityLevel(kind: kind, value: value)
            let (key, value) = (self.key, self.value)
            let output = try await withOpenEstate(db: db) { kit, handle in
                try await qualityLevelOutput(key, value: value, table: try await kit.preferenceTable(for: handle), now: Date())
            }
            print(output ?? ""); return
        }
        let key = try preferenceKey(self.key)
        guard let value = EstatePreferenceValue(rawValue: self.value),
              key.allowedValues.contains(value) else {
            let allowed = key.allowedValues.map(\.rawValue).joined(separator: ", ")
            throw ValidationError("invalid value '\(self.value)' for '\(key.rawValue)'; allowed: \(allowed)")
        }
        // Print what the estate holds after the write, not what was asked for,
        // so the output is the read-back proof the value landed.
        let stored = try await withOpenEstate(db: db) { kit, handle in
            try await kit.provisionPreference(key, value, for: handle, now: Date())
            return try await kit.provisionedPreference(key, for: handle)
        }
        print("\(key.rawValue) \(stored.rawValue)")
    }
}
