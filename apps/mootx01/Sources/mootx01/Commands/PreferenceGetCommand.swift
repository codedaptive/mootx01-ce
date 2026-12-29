// PreferenceGetCommand.swift
//
// `mootx01 preference get <key>`.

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

// MARK: - preference get <key>

struct PreferenceGetCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "get",
        abstract: "Print one estate preference's current value (`on` or `off`)."
    )

    @Argument(help: "Preference key. One of: \(allowedKeyList).")
    var key: String

    @Option(name: .long, help: "Estate to read: a registered name, or a pathname to attach a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        if key == RuntimeMemoryPreference.key {
            guard db == nil else { throw ValidationError("runtime memory budget is device-wide; omit --db") }
            print(try RuntimeMemoryPreference.read(directory: EstateCatalog.configurationDirectory).map(String.init) ?? "default")
            return
        }
        if key == FactExtractionSwitch.key {
            let enabled = try await withOpenEstate(db: db) { kit, handle in
                try await FactExtractionSwitch.read(kit: kit, handle: handle)
            }
            print(enabled ? "on" : "off"); return
        }
        if key.hasPrefix("feature_preference.") || key.hasPrefix("device_execution.") {
            let raw = try await withOpenEstate(db: db) { kit, handle in try await kit.workerPreferenceJSON(key: key, for: handle) }
            print(raw ?? "default"); return
        }
        if preferenceTableKeys.contains(where: { $0.row.rawValue == key }) {
            let key = self.key
            let output = try await withOpenEstate(db: db) { kit, handle in
                try await preferenceTableRowOutput(key, value: nil, table: try await kit.preferenceTable(for: handle), now: Date())
            }
            print(output ?? "default"); return
        }
        if let kind = qualityLevelKind(key) {
            try validateQualityLevel(kind: kind, value: nil)
            let key = self.key
            let output = try await withOpenEstate(db: db) { kit, handle in
                try await qualityLevelOutput(key, value: nil, table: try await kit.preferenceTable(for: handle), now: Date())
            }
            print(output ?? ""); return
        }
        let key = try preferenceKey(self.key)
        let value = try await withOpenEstate(db: db) { kit, handle in
            try await kit.provisionedPreference(key, for: handle)
        }
        print(value.rawValue)
    }
}
