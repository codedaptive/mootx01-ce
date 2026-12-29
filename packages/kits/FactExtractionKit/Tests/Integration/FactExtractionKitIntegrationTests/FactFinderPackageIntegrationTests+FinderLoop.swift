import CryptoKit
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport
@testable import FactExtractionKitProviders
import ModelRuntimeKit

extension FactFinderPackageIntegrationTests {
    @Test func finderLoopUnpinnedFileIsIgnored() throws {
        let directory = try Self.package()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data("not JSON".utf8).write(to: directory.appendingPathComponent("finder_loop.json"))
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        #expect(FactFinderPackage.finderLoopFileName == "finder_loop.json")
        #expect(package.finderLoop == nil)
    }

    @Test func finderLoopPinnedFileLoadsParameters() throws {
        let data = try Data(contentsOf: Self.conformance.appendingPathComponent("finder_loop_params_r5.json"))
        let pin = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        let directory = try Self.package(edits: [["target": "manifest", "path": ["finder_loop_sha256"], "value": pin]])
        defer { try? FileManager.default.removeItem(at: directory) }
        try data.write(to: directory.appendingPathComponent("finder_loop.json"))
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        #expect(try package.finderLoop == FactFinderLoopParameters(data: data))
        let rerouted = try package.applyingQualityLevels([:])
        #expect(try rerouted.finderLoop == FactFinderLoopParameters(data: data))
    }

    @Test func finderLoopPinMismatchIsRefused() throws {
        let directory = try Self.package(edits: [["target": "manifest", "path": ["finder_loop_sha256"], "value": String(repeating: "0", count: 64)]])
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data("{}".utf8).write(to: directory.appendingPathComponent("finder_loop.json"))
        #expect(throws: FactExtractionError.invalidRequest("invalid finder loop parameters")) {
            try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        }
    }

    @Test func finderLoopPinnedMissingFileIsRefused() throws {
        let directory = try Self.package(edits: [["target": "manifest", "path": ["finder_loop_sha256"], "value": String(repeating: "0", count: 64)]])
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect(throws: FactExtractionError.invalidRequest("invalid finder loop parameters")) {
            try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        }
    }

    @Test func finderLoopPinnedInvalidParametersPassThroughRefusal() throws {
        let data = Data("[]".utf8)
        let pin = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        let directory = try Self.package(edits: [["target": "manifest", "path": ["finder_loop_sha256"], "value": pin]])
        defer { try? FileManager.default.removeItem(at: directory) }
        try data.write(to: directory.appendingPathComponent("finder_loop.json"))
        #expect(throws: FactExtractionError.invalidRequest("invalid finder loop parameters: not a well-formed JSON object")) {
            try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        }
    }

    @Test func finderLoopNonStringPinFailsManifestDecode() throws {
        let directory = try Self.package(edits: [["target": "manifest", "path": ["finder_loop_sha256"], "value": 1]])
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect(throws: FactExtractionError.invalidRequest("invalid finder package manifest")) {
            try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        }
    }
}
