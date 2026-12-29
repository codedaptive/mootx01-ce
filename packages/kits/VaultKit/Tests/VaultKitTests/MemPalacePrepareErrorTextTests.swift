import Testing
@testable import VaultKit

@Suite("MemPalace prepare error text")
struct MemPalacePrepareErrorTextTests {
    enum Scan {
        case segmentLookup
        case metadataScan
    }

    /// VAULTKIT_SPEC § 6, adapterError row: prepare errors name the query.
    /// Covers the adapter scans that take a connection (segment lookup, metadata scan).
    /// The entities and triples scans need real files; their prepare prefixes are covered
    /// by ChromaAdapterErrorIntegrationTests.knowledgeGraphPrepareFailuresNameTheScan.
    /// The two PalaceBridge labels need a real palace and remain checked by review.
    @Test(arguments: [
        (Scan.segmentLookup, "prepare segment lookup: "),
        (Scan.metadataScan, "prepare metadata scan: "),
    ])
    func prepareFailureNamesTheStepAndQuery(scan: Scan, expected: String) throws {
        let db = try SQLiteReadOnly(path: ":memory:")
        do {
            switch scan {
            case .segmentLookup:
                _ = try MemPalaceChromaAdapter.metadataSegmentID(
                    db: db, collection: "mempalace_drawers")
            case .metadataScan:
                _ = try MemPalaceChromaAdapter.metadataRows(db: db, segmentID: "segment")
            }
            Issue.record("Expected an adapterError from \(scan)")
        } catch let VaultKitError.adapterError(message) {
            #expect(message.hasPrefix(expected))
        } catch {
            Issue.record("Expected adapterError, got \(error)")
        }
    }
}
