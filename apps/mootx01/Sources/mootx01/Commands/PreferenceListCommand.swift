// PreferenceListCommand.swift
//
// `mootx01 preference list`.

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

// MARK: - preference list

struct PreferenceListCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "list",
        abstract: "Print every estate preference with its current value, one `<key> <value>` per line."
    )

    @Option(name: .long, help: "Estate to read: a registered name, or a pathname to attach a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        let lines = try await withOpenEstate(db: db) { kit, handle -> [String] in
            var lines = [FactExtractionSwitch.line(enabled: try await FactExtractionSwitch.read(kit: kit, handle: handle))]
            for key in EstatePreferenceKey.allCases {
                let value = try await kit.provisionedPreference(key, for: handle)
                lines.append("\(key.rawValue) \(value.rawValue)")
            }
            let workerPreferences = try await kit.workerPreferences(for: handle)
            for key in workerPreferences.keys.sorted() { lines.append("\(key) \(workerPreferences[key]!)") }
            lines.append("device_execution.<deviceId>.<taskId> default (auto; local or defer override)")
            let rows = try await kit.preferenceTable(for: handle).values()
            for entry in preferenceTableKeys { lines.append("\(entry.row.rawValue) \(rows[entry.row] ?? "default")") }
            let levels = try await kit.preferenceTable(for: handle).qualityLevelRows()
            for kind in FactQualityLevelSetting.kinds {
                lines.append("\(FactQualityLevelSetting.key(kind)) \(levels[kind] ?? String(FactQualityLevelSetting.defaultLevel))")
            }
            return lines
        }
        for line in lines { print(line) }
        print("runtime_memory_budget_bytes \(try RuntimeMemoryPreference.read(directory: EstateCatalog.configurationDirectory).map(String.init) ?? "default")")
    }
}
