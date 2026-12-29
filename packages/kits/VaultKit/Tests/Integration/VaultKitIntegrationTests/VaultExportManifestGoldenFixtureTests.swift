import Foundation
import Testing
@testable import VaultKit
import VaultKitTestSupport

@Suite("VaultExportManifest golden fixture")
struct VaultExportManifestGoldenFixtureTests {
    private struct Golden: Decodable {
        struct Stamp: Decodable { let text: String; let drawerID: String? }
        struct BatchStamp: Decodable { let path: String; let text: String; let drawerID: String? }
        struct BatchCase: Decodable {
            let name: String
            let stamps: [BatchStamp]
            let stampedAtEpochSeconds: Double
            let expected: String
        }
        struct RoundTrip: Decodable { let input: String; let expected: String }
        struct LosslessNumbers: Decodable {
            let input: String
            let stamps: [String: Stamp]
            let stampedAtEpochSeconds: Double
            let expected: String
        }
        struct DecodeCase: Decodable {
            let name: String
            let inputBase64: String
            let expected: String?
            let error: String?
        }
        struct Nesting: Decodable {
            let maximumDepth: Int
            let depthCounts: String
            let shape: String
            let acceptedDepth: Int
            let refusedDepth: Int
            let error: String
        }
        let bigNumbers: LosslessNumbers
        let canonicalKeyBatch: [BatchCase]
        let canonicalKeyMerge: LosslessNumbers
        let decodeCases: [DecodeCase]
        let nesting: Nesting
        let losslessNumbers: LosslessNumbers
        let stampedAtEpochSeconds: Double
        let stamps: [String: Stamp]
        let expected: String
        let roundTrip: RoundTrip
    }

    private func fixture() throws -> Golden {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/resident/export_manifest_v2_golden.json")
        return try JSONDecoder().decode(Golden.self, from: Data(contentsOf: url))
    }

    @Test func sharedBigNumbersFixture() throws {
        let vector = try fixture().bigNumbers
        let stamps = vector.stamps.mapValues { VaultExportManifestEntry(sha256: VaultExportManifestEntry.sha256Hex(of: $0.text), drawerID: $0.drawerID) }
        let result = Result { try VaultExportManifest.decode(Data(vector.input.utf8)).merging(stamps, stampedAt: Date(timeIntervalSince1970: vector.stampedAtEpochSeconds)) }
        #expect((try? result.get()).map { String(decoding: $0.encoded(), as: UTF8.self) } == vector.expected)
    }

    @Test func canonicalKeyMergeSharedFixture() throws {
        let vector = try fixture().canonicalKeyMerge
        let stamps = vector.stamps.mapValues { VaultExportManifestEntry(sha256: VaultExportManifestEntry.sha256Hex(of: $0.text), drawerID: $0.drawerID) }
        let result = try VaultExportManifest.decode(Data(vector.input.utf8)).merging(stamps, stampedAt: Date(timeIntervalSince1970: vector.stampedAtEpochSeconds))
        let actual = String(decoding: result.encoded(), as: UTF8.self)
        #expect(actual.utf8.elementsEqual(vector.expected.utf8), "\(actual)")
    }

    @Test func canonicalKeyBatchSharedFixture() throws {
        for vector in try fixture().canonicalKeyBatch {
            var stamps = ResidentManifestStamps()
            for stamp in vector.stamps {
                stamps.stamp(path: stamp.path, vaultText: stamp.text, drawerID: stamp.drawerID)
            }
            let files = MemoryResidentVaultFiles()
            stamps.commit(to: files, stampedAt: Date(timeIntervalSince1970: vector.stampedAtEpochSeconds))
            let actual = try files.read(files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath))
            #expect(actual.utf8.elementsEqual(vector.expected.utf8), "\(vector.name): \(actual)")
        }
    }

    @Test func sharedDecodeCases() throws {
        for vector in try fixture().decodeCases {
            let data = try #require(Data(base64Encoded: vector.inputBase64), "Invalid base64 in \(vector.name)")
            let result = Result { try VaultExportManifest.decode(data) }
            if let expected = vector.expected {
                #expect(vector.error == nil, "\(vector.name)")
                #expect((try? result.get()).map { String(decoding: $0.encoded(), as: UTF8.self) } == expected, "\(vector.name)")
            } else if let expectedError = vector.error {
                if case .failure(VaultKitError.adapterError(let message)) = result {
                    #expect(message == expectedError, "\(vector.name)")
                } else {
                    Issue.record("\(vector.name): expected adapterError \(expectedError), got \(result)")
                }
            } else {
                Issue.record("\(vector.name): missing expected result")
            }
        }
    }

    @Test func sharedNestingFixture() throws {
        let vector = try fixture().nesting
        #expect(vector.maximumDepth == 127)
        #expect(vector.depthCounts == "Every array and object on the path counts, including the root object. The limit matches serde_json's default limit for Rust parity.")
        #expect(vector.shape == "A valid manifest with unknown key \"deep\" holding nested arrays.")
        #expect(vector.acceptedDepth == 127)
        #expect(vector.refusedDepth == 128)
        for depth in [vector.acceptedDepth, vector.refusedDepth] {
            let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"deep":"#
                + String(repeating: "[", count: depth - 1) + "0"
                + String(repeating: "]", count: depth - 1) + "}"
            let result = Result { _ = try VaultExportManifest.decode(Data(input.utf8)) }
            if depth == vector.acceptedDepth {
                #expect(throws: Never.self) { try result.get() }
            } else if case .failure(VaultKitError.adapterError(let message)) = result {
                #expect(message == vector.error)
            } else {
                Issue.record("Expected nesting adapterError")
            }
        }
    }

    @Test func sharedFixtureMatchesCanonicalBytes() throws {
        let fixture = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/resident/export_manifest_v2_golden.json")
        let vector = try JSONDecoder().decode(Golden.self, from: Data(contentsOf: fixture))
        let empty = try VaultExportManifest.decode(Data(#"{"version":2,"exportedAt":"old","noteCount":0,"files":{}}"#.utf8))
        let stamps = vector.stamps.mapValues { VaultExportManifestEntry(sha256: VaultExportManifestEntry.sha256Hex(of: $0.text), drawerID: $0.drawerID) }
        let merged = empty.merging(stamps, stampedAt: Date(timeIntervalSince1970: vector.stampedAtEpochSeconds))
        #expect(merged.encoded() == Data(vector.expected.utf8))
        #expect(try VaultExportManifest.decode(Data(vector.expected.utf8)).encoded() == Data(vector.expected.utf8))
        #expect(try VaultExportManifest.decode(Data(vector.roundTrip.input.utf8)).encoded() == Data(vector.roundTrip.expected.utf8))
        #expect(try VaultExportManifest.decode(Data(vector.roundTrip.expected.utf8)).encoded() == Data(vector.roundTrip.expected.utf8))
        let lossless = vector.losslessNumbers
        let losslessStamps = lossless.stamps.mapValues { VaultExportManifestEntry(sha256: VaultExportManifestEntry.sha256Hex(of: $0.text), drawerID: $0.drawerID) }
        let losslessManifest = try VaultExportManifest.decode(Data(lossless.input.utf8))
        let losslessMerged = losslessManifest.merging(losslessStamps, stampedAt: Date(timeIntervalSince1970: lossless.stampedAtEpochSeconds))
        #expect(String(decoding: losslessMerged.encoded(), as: UTF8.self) == lossless.expected)
        #expect(String(decoding: try VaultExportManifest.decode(Data(lossless.expected.utf8)).encoded(), as: UTF8.self) == lossless.expected)
    }
}
