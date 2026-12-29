// BenchPathsTests/ResultsDirTests.swift
//
// Pins the default output folder every Swift bench binary writes to.

import Foundation
import Testing
@testable import BenchPaths

@Suite("Default results directory")
struct ResultsDirTests {

    /// A file under `swift-bench/Sources/<Target>/` resolves to the lane's
    /// tracked `results/<date>-<hardware-tag>/` folder.
    @Test("Source path maps to apps/moot-math-speedtest/results/<date>-<hw>")
    func mapsSourcePathToLaneResults() {
        let dir = defaultResultsDir(
            sourceFile: "/w/apps/moot-math-speedtest/swift-bench/Sources/StressTest/main.swift",
            date: "2026-10-15",
            hardwareTag: "apple-m5-max")
        #expect(dir == "/w/apps/moot-math-speedtest/results/2026-10-15-apple-m5-max")
    }

    /// The shapes the executables must not silently accept: Swift 6 `#file`
    /// (module-relative, no directories), a file at the wrong depth, and a
    /// file in a folder that is not swift-bench/Sources.
    @Test("Paths outside swift-bench/Sources/<Target>/ are rejected")
    func rejectsWrongShapes() {
        #expect(laneRoot(sourceFile: "StressTest/main.swift") == nil)
        #expect(laneRoot(sourceFile: "/w/apps/moot-math-speedtest/swift-bench/Sources/main.swift") == nil)
        #expect(laneRoot(sourceFile: "/w/apps/moot-math-speedtest/swift-bench/Sources/StressTest/deep/main.swift") == nil)
        #expect(laneRoot(sourceFile: "/w/apps/moot-math-speedtest/other/Sources/StressTest/main.swift") == nil)
    }

    /// Run against the real tree: the executables that call
    /// `defaultResultsDir` must exist at the depth the shape check demands,
    /// and the folder it resolves to must sit in the tracked `results/`
    /// folder (it holds README.md). Moving a main.swift to another depth, or
    /// renaming a target folder, fails here.
    @Test("Real executables resolve to the existing results folder")
    func resolvesToExistingResultsFolder() {
        // This file is swift-bench/Tests/BenchPathsTests/<file>: four
        // components below the lane root, like the executables' main.swift.
        var laneRoot = URL(fileURLWithPath: #filePath)
        for _ in 0..<4 { laneRoot.deleteLastPathComponent() }

        for target in ["StressTest", "TopKBench", "MLBench", "CatalogBench", "FDCBench"] {
            let main = laneRoot
                .appendingPathComponent("swift-bench/Sources/\(target)/main.swift").path
            #expect(FileManager.default.fileExists(atPath: main), "\(main) missing")

            let dir = defaultResultsDir(
                sourceFile: main, date: "2026-10-15", hardwareTag: "test-hw")
            let url = URL(fileURLWithPath: dir)
            #expect(url.lastPathComponent == "2026-10-15-test-hw")
            #expect(url.deletingLastPathComponent().lastPathComponent == "results")
            #expect(FileManager.default.fileExists(
                atPath: url.deletingLastPathComponent().appendingPathComponent("README.md").path))
        }
    }

    /// The single-file benches (ml, catalog, fdc) default to a named file in
    /// the same dated folder.
    @Test("Single-file benches place their file in the dated folder")
    func placesSingleFileBenchesInTheDatedFolder() {
        let source = "/w/apps/moot-math-speedtest/swift-bench/Sources/FDCBench/main.swift"
        let file = defaultResultsFile(
            sourceFile: source, date: "2026-10-15", hardwareTag: "test-hw",
            fileName: "fdc-swift.json")
        #expect(file == "/w/apps/moot-math-speedtest/results/2026-10-15-test-hw/fdc-swift.json")
    }

}
