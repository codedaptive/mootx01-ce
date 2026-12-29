import Foundation
import Testing
import VaultKit
@testable import AriaMCP

@Suite struct VaultToolsManifestVersionGateTests {
    private func manifest(_ version: Int?) throws -> VaultExportManifest {
        var value = try VaultExportManifest.decode(Data(#"{"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#.utf8))
        value.version = version
        return value
    }

    @Test func absentManifestReturns() {
        #expect(throws: Never.self) { try VaultTools.requireMergeableManifest(nil) }
    }

    @Test func legacyManifestReturns() throws {
        let value = try manifest(nil)
        #expect(throws: Never.self) { try VaultTools.requireMergeableManifest(value) }
    }

    @Test func currentVersionReturns() throws {
        let value = try manifest(2)
        #expect(throws: Never.self) { try VaultTools.requireMergeableManifest(value) }
    }

    @Test func newerVersionIsRefused() throws {
        let value = try manifest(3)
        #expect(throws: VaultKitError.adapterError("The export manifest has version 3, newer than 2, so it is left unchanged")) {
            try VaultTools.requireMergeableManifest(value)
        }
    }
}
