import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension DatasetHandleTests {
    // MARK: - captureDatasetHandle bitmap verification

    @Test("captureDatasetHandle sets contentKind to .dataset")
    func captureSetContentKind() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, _) = try await captureHandle(estate)
        // Drawer.contentKind reads bits 6–11 of operationalBitmap via BitField.
        #expect(drawer.contentKind == .dataset,
                "expected .dataset, got \(drawer.contentKind)")
    }

    @Test("captureDatasetHandle sets captureChannel to .typed")
    func captureSetsTypedChannel() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, _) = try await captureHandle(estate)
        // Drawer.captureChannel reads bits 0–5 of operationalBitmap.
        #expect(drawer.captureChannel == .typed,
                "expected .typed channel, got \(drawer.captureChannel)")
    }

    @Test("captureDatasetHandle initialises state to .active")
    func captureInitialisesActiveState() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, _) = try await captureHandle(estate)
        #expect(drawer.state == .active)
    }

    @Test("captureDatasetHandle sets sensitivity in adjectiveBitmap")
    func captureSensitivity() async throws {
        let (estate, _) = try await makeEstate()
        let datasetId = UUID()
        let columns = [DatasetColumnSummary(name: "v", dataType: "INTEGER")]
        let drawer = try await estate.captureDatasetHandle(
            datasetId:         datasetId,
            columns:           columns,
            rowCount:          0,
            sourceDescription: "test",
            room:              "test-room",
            addedBy:           "test-agent",
            sensitivity:       .restricted,
            latticeAnchor:     LatticeAnchor(udcCode: "004"),
            now:               TestInstant.now
        )
        // Drawer.adjectiveSensitivity reads bits 6–11 of adjectiveBitmap (cookbook §2.3).
        // (Named 'adjectiveSensitivity' to avoid collision with provenance sensitivity.)
        #expect(drawer.adjectiveSensitivity == .restricted,
                "expected .restricted, got \(drawer.adjectiveSensitivity)")
    }

    @Test("captureDatasetHandle uses dataset-handle sentinel as embeddingModelID")
    func captureEmbeddingModelIDIsSentinel() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, _) = try await captureHandle(estate)
        #expect(drawer.embeddingModelID == datasetHandleEmbeddingModelID)
    }

    @Test("captureDatasetHandle stores DatasetHandleContent as JSON in content field")
    func captureContentFieldDecodes() async throws {
        let (estate, _) = try await makeEstate()
        let datasetId = UUID()
        let columns = [DatasetColumnSummary(name: "ts", dataType: "REAL")]
        let (drawer, _) = try await captureHandle(estate, datasetId: datasetId)
        let decoded = try DatasetHandleContent.decode(from: drawer.content)
        #expect(decoded.datasetId == datasetId)
        // Row count and description from captureHandle fixture.
        #expect(decoded.rowCount == 42)
        #expect(decoded.sourceDescription == "test fixture CSV")
        _ = columns // suppress unused-variable warning
    }

    @Test("captureDatasetHandle throws invalidContent when room is empty")
    func captureEmptyRoomThrows() async throws {
        let (estate, _) = try await makeEstate()
        await #expect(throws: LocusKitError.self) {
            _ = try await estate.captureDatasetHandle(
                datasetId:         UUID(),
                columns:           [],
                rowCount:          0,
                sourceDescription: "",
                room:              "",         // <-- invalid
                addedBy:           "agent",
                latticeAnchor:     LatticeAnchor(udcCode: "004"),
                now:               TestInstant.now
            )
        }
    }

    @Test("captureDatasetHandle throws invalidContent when addedBy is empty")
    func captureEmptyAddedByThrows() async throws {
        let (estate, _) = try await makeEstate()
        await #expect(throws: LocusKitError.self) {
            _ = try await estate.captureDatasetHandle(
                datasetId:         UUID(),
                columns:           [],
                rowCount:          0,
                sourceDescription: "",
                room:              "room",
                addedBy:           "",         // <-- invalid
                latticeAnchor:     LatticeAnchor(udcCode: "004"),
                now:               TestInstant.now
            )
        }
    }

    @Test("captureDatasetHandle throws invalidContent when udcCode is empty")
    func captureEmptyUdcCodeThrows() async throws {
        let (estate, _) = try await makeEstate()
        await #expect(throws: LocusKitError.self) {
            _ = try await estate.captureDatasetHandle(
                datasetId:         UUID(),
                columns:           [],
                rowCount:          0,
                sourceDescription: "",
                room:              "room",
                addedBy:           "agent",
                latticeAnchor:     LatticeAnchor(udcCode: ""), // <-- invalid
                now:               TestInstant.now
            )
        }
    }
}
