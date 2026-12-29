// DatasetToolsTests.swift
// AriaMcpKit
//
// Tests for the dataset MCP tool surface.
//
// Coverage:
//   - Tool projection: 3 dataset tools present, all carry .interface provenance.
//   - Size cap constant: DatasetTools.csvPathSizeCapBytes == 100 MiB.
//   - CSV numeric conversion, in DatasetToolsTests+NumericConversion.swift:
//     CSV inference needs finite values, and a FLOAT-hinted CSV cell that
//     parses nonfinite stays text. The store-reading tests (a nonfinite numeric
//     string keeps its original text; INT-hinted doubles convert exactly below
//     2^63) are in Tests/Integration/AriaMCPIntegrationTests/DatasetToolsTests.swift.
//
// The shared harness is in DatasetToolsTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// `.serialized`: each test case opens live in-memory estates and may touch
/// the filesystem (the csv_path fixtures under the home directory) — same
/// discipline as LensToolsTests and VaultToolsTests.
@Suite("Dataset tools", .serialized, .scratchDirectory)
struct DatasetToolsTests {

    // MARK: - Tool projection

    @Test func toolListContainsThreeDatasetTools() {
        let names = Set(ToolProjection.tools().map(\.name))
        #expect(names.contains("moot_file_dataset"))
        #expect(names.contains("moot_dataset_query"))
        #expect(names.contains("moot_dataset_stats"))
    }

    @Test func datasetToolsCarryInterfaceProvenance() {
        // Dataset tools are AI-client-facing CRUD operations (they carry an
        // optional estateID like all interface tools), so they carry the
        // .interface provenance per DatasetTools.swift design note.
        let datasetTools = ToolProjection.tools().filter {
            DatasetTools.isDatasetTool($0.name)
        }
        #expect(datasetTools.count == 3)
        for tool in datasetTools {
            #expect(tool.provenance == .interface,
                "\(tool.name) must carry .interface provenance")
        }
    }

    // MARK: - Size cap constant

    @Test func csvPathSizeCapConstantIsHundredMiB() {
        // The constant is `internal` in DatasetTools — accessible via @testable import.
        #expect(DatasetTools.csvPathSizeCapBytes == 100 * 1_048_576,
            "csvPathSizeCapBytes must be exactly 100 MiB (104,857,600 bytes)")
    }
}
