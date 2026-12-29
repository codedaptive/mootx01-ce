import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// Shared setup for the JsonImportBridge unit suites. A suite conforms to the
// narrowest protocol that gives it the helpers it calls:
// - JsonImportSuite: the fixture seed, the parse helpers and the minimal seed body.
// - JsonImportEstateSuite: adds openEstate(), owned by the suite's estateOwner.
// - JsonImportSeedFileSuite: adds tempSeedFile(_:), named with the suite's seedFilePrefix.
protocol JsonImportSuite {}

extension JsonImportSuite {

    static var fixtureSeedURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/seedfile/valid_seed.json")
    }

    /// Parse helper: run the validator over raw JSON text at default limits.
    func parse(
        _ json: String,
        limits: JsonImportLimits = .default
    ) throws -> JsonSeedFile {
        try JsonSeedFile.parse(data: Data(json.utf8), limits: limits, now: Date(timeIntervalSince1970: 1_790_000_000))
    }

    /// Expect `parse` to throw `VaultKitError.seedFileInvalid` whose message
    /// contains every given fragment (the "one error naming the first
    /// offending element" contract).
    func expectParseError(
        _ json: String,
        limits: JsonImportLimits = .default,
        contains fragments: [String],
        sourceLocation: SourceLocation = #_sourceLocation
    ) {
        do {
            _ = try parse(json, limits: limits)
            Issue.record(
                "expected seedFileInvalid containing \(fragments); parse succeeded",
                sourceLocation: sourceLocation)
        } catch let VaultKitError.seedFileInvalid(message) {
            for fragment in fragments {
                #expect(
                    message.contains(fragment),
                    "error message must contain \"\(fragment)\"; got: \(message)",
                    sourceLocation: sourceLocation)
            }
        } catch {
            Issue.record(
                "expected VaultKitError.seedFileInvalid; got \(error)",
                sourceLocation: sourceLocation)
        }
    }

    /// A minimal valid seed body the failure tests mutate one element at a time.
    func seed(
        records: String = """
        [{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]
        """,
        facts: String = "[]",
        tunnels: String = "[]"
    ) -> String {
        """
        {"format_version": 1, "name": "t", "records": \(records),
         "facts": \(facts), "tunnels": \(tunnels)}
        """
    }
}

/// A suite that opens in-memory estates owned by its own owner identifier.
protocol JsonImportEstateSuite: JsonImportSuite {
    static var estateOwner: String { get }
}

extension JsonImportEstateSuite {

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: Self.estateOwner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }
}

/// A suite that also writes seed JSON to temp files named with its own prefix.
protocol JsonImportSeedFileSuite: JsonImportEstateSuite {
    static var seedFilePrefix: String { get }
}

extension JsonImportSeedFileSuite {

    /// Write a seed JSON string to a temp file and return its URL.
    func tempSeedFile(_ json: String) throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("\(Self.seedFilePrefix)\(UUID().uuidString).json")
        try Data(json.utf8).write(to: url)
        return url
    }
}
