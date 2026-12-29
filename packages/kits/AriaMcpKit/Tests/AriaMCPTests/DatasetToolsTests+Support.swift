// DatasetToolsTests+Support.swift: the shared harness for the dataset tools suite (estate, csv_path filing); the stored-row reader is AriaMCPTestSupport/storedRowsByKey.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

extension DatasetToolsTests {

    func openEstate(
        in kit: GeniusLocusKit, owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        return try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
    }

    /// File a CSV through the selected `csv_path` lower and return its stored rows.
    ///
    /// `csv_path` is confined to `NSHomeDirectory()` (`resolveCSVPath`), which the
    /// temp scratch directory is not, so the fixture sits in a uniquely named
    /// directory under home and is removed when this helper returns.
    func fileCSVRows(
        _ csv: String, columns: [JSONValue], kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> [String: [String: TypedValue]] {
        let dir = URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
            .appendingPathComponent(".ariamcp-csv-tests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("import.csv")
        try Data(csv.utf8).write(to: file)
        let filed = try await DatasetTools.directFileDataset(
            arguments: [
                "name": .string("csv-fixture"),
                "location": .string("tests/dataset"),
                "columns": .array(columns),
                "csv_path": .string(file.path),
            ],
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_788_912_000))
        let datasetID = try #require(filed.objectValue?["dataset_id"]?.stringValue)
        return try await storedRowsByKey(kit, handle: handle, datasetID: datasetID)
    }
}
