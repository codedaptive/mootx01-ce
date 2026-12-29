import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

struct ModelPackageDescriptorAssetCoverageTests {
    enum Row: String, CaseIterable, CustomTestStringConvertible {
        case rootThroughAlias, assetsUnderAlias, symlinkChild, unlistedFile
        var testDescription: String { rawValue }
    }

    @Test(arguments: Row.allCases)
    func validateAssetCoverage(row: Row) throws {
        let files = try PackageFiles()
        let aliasParent = FileManager.default.temporaryDirectory
            .appendingPathComponent("p08-alias-\(UUID())", isDirectory: true)
        defer {
            files.remove()
            try? FileManager.default.removeItem(at: aliasParent)
        }
        try FileManager.default.createDirectory(at: aliasParent, withIntermediateDirectories: true)
        let alias = aliasParent.appendingPathComponent("package", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: alias, withDestinationURL: files.directory)

        switch row {
        case .rootThroughAlias:
            try files.descriptor(pathsUnder: files.directory.path).validateAssetCoverage(roots: [alias])
        case .assetsUnderAlias:
            try files.descriptor(pathsUnder: alias.path).validateAssetCoverage(roots: [files.directory])
        case .symlinkChild:
            try FileManager.default.createSymbolicLink(at: files.directory.appendingPathComponent("link.bin"),
                withDestinationURL: files.weightsURL)
            #expect(throws: RuntimeFailure.assetMismatch) {
                try files.descriptor().validateAssetCoverage(roots: [files.directory])
            }
        case .unlistedFile:
            try Data("unlisted".utf8).write(to: files.directory.appendingPathComponent("extra.bin"))
            #expect(throws: RuntimeFailure.assetMismatch) {
                try files.descriptor().validateAssetCoverage(roots: [files.directory])
            }
        }
    }
}
