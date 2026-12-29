import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Fixture

/// One vector from `retired_counts_upgrade_vectors.json`. The decoder maps the
/// snake_case JSON keys onto these camelCase properties.
struct RetiredCountsFixtureVector: Decodable, Sendable {
    let name: String
    let modelId: String
    let modelVersion: String
    let countsHex: String
    let classification: String
    /// `nil` where the frozen contract does not pin the reason.
    let reason: String?
    /// The action with zero references: wouldDelete for an eligible frame, else unchanged.
    let action: String
    let note: String
}

extension CorpusCountsUpgradeTestsFixture {
    struct RetiredCountsFixture: Decodable, Sendable {
        let schema: String
        let vectors: [RetiredCountsFixtureVector]
    }

    enum RetiredCountsTestError: Error {
        case unreadableHex(String)
        case unknownLabel(String)
        case noSuchVector(String)
    }

    static func loadRetiredCountsFixture() throws -> RetiredCountsFixture {
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        let url = sharedVectorsURL(for: "retired_counts_upgrade_vectors.json")
        return try decoder.decode(RetiredCountsFixture.self, from: Data(contentsOf: url))
    }

    /// The parameterized vector list. A load failure leaves it empty, and the
    /// `fixtureLoads` test fails on that, so a missing fixture cannot pass silently.
    static let retiredCountsVectors: [RetiredCountsFixtureVector] =
        (try? loadRetiredCountsFixture().vectors) ?? []

    static func fixtureData(_ name: String) throws -> Data {
        guard let vector = retiredCountsVectors.first(where: { $0.name == name }) else {
            throw RetiredCountsTestError.noSuchVector(name)
        }
        return try hexData(vector.countsHex)
    }

    /// Decodes a lowercase or uppercase hex string into bytes. The empty string is the
    /// empty blob, which is the invalidation sentinel.
    static func hexData(_ hex: String) throws -> Data {
        guard hex.count % 2 == 0 else { throw RetiredCountsTestError.unreadableHex(hex) }
        var out = Data()
        out.reserveCapacity(hex.count / 2)
        var index = hex.startIndex
        while index < hex.endIndex {
            let next = hex.index(index, offsetBy: 2)
            guard let byte = UInt8(hex[index..<next], radix: 16) else {
                throw RetiredCountsTestError.unreadableHex(hex)
            }
            out.append(byte)
            index = next
        }
        return out
    }

    static func lowerHex(_ bytes: Data) -> String {
        bytes.map { String(format: "%02x", $0) }.joined()
    }

    static func parseClassification(_ label: String) throws -> CorpusCountsUpgradeClassification {
        switch label {
        case "ownedRetiredRI": return .ownedRetiredRI
        case "ownedRetiredLSA": return .ownedRetiredLSA
        case "preserved": return .preserved
        case "mixed": return .mixed
        default: throw RetiredCountsTestError.unknownLabel(label)
        }
    }

    static func parseReason(_ label: String) throws -> CorpusCountsUpgradeReason {
        switch label {
        case "stockRetiredRI": return .stockRetiredRI
        case "stockRetiredLSA": return .stockRetiredLSA
        case "currentGeneration": return .currentGeneration
        case "unsupportedIdentity": return .unsupportedIdentity
        case "unsupportedFormat": return .unsupportedFormat
        case "sentinel": return .sentinel
        case "seedMismatch": return .seedMismatch
        case "identityMismatch": return .identityMismatch
        case "malformedFrame": return .malformedFrame
        case "referencesPresent": return .referencesPresent
        default: throw RetiredCountsTestError.unknownLabel(label)
        }
    }

    static func parseAction(_ label: String) throws -> CorpusCountsUpgradeAction {
        switch label {
        case "wouldDelete": return .wouldDelete
        case "deleted": return .deleted
        case "unchanged": return .unchanged
        default: throw RetiredCountsTestError.unknownLabel(label)
        }
    }
}
