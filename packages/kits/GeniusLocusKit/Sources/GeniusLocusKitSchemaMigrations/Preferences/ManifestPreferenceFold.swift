import PersistenceKitSchemaMigrations
import GeniusLocusKit
import Foundation
import LocusKit
import PersistenceKit

public enum ManifestPreferenceFold {
    public struct Report: Equatable, Sendable {
        public let found: [String]
        public let copied: [String]

        public init(found: [String], copied: [String]) {
            self.found = found
            self.copied = copied
        }
    }

    public static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, table: EstatePreferenceTable, now: Date
    ) async throws -> Report {
        try await requirePreferenceMigration(storage: storage, admission: admission)
        let held = try await ManifestRows.values(in: storage, matching: EstateSettingKeys.contains)
        guard !held.isEmpty else { return Report(found: [], copied: []) }
        let found = held.keys.sorted()
        var toCopy: [(String, String)] = []
        for key in found where key != factExtractionPreferenceKey {
            if try await !table.holdsRow(key) { toCopy.append((key, held[key]!)) }
        }
        if !toCopy.isEmpty { try await table.write(toCopy, now: now) }
        try await ManifestRows.remove(found, from: storage)
        return Report(found: found, copied: toCopy.map(\.0))
    }

    private static let factExtractionPreferenceKey =
        EstateSettingKeys.featurePreferencePrefix + FactDerivationAdapter.taskID
}
