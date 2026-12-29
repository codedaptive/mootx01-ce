// Past 150 lines: the fixtures, frame byte helpers, error assertions and malformed rows for ContentEngineAccountingFoundationTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ContentEngineAccountingFoundationTests {
    // MARK: - Fixtures

    static let fixedNow = Date(timeIntervalSince1970: 1_750_000_000)
    static let validChunkID = "7f0c5a52-3d1b-4c8e-9a61-2b5f0e7d4c10"
    static let accountingKit = "CorpusKitIngestWork"
    static let accountingTables = ["corpus_ingest_work", "corpus_ingest_model_work", "corpus_ingest_checkpoints"]

    /// CIMV with no bindings (contract vector).
    static let emptyBindings = bytesFromHex("43494d560100000000")
    /// CIMV with one binding, modelVersion "v1", codec [1, 2] (contract vector).
    static let oneBinding = bytesFromHex("43494d560101000000020000007631020000000102")
    /// CIAT, estate epoch 1, revision 2, no resources (contract vector).
    static let emptySnapshotEstate1Rev2 = bytesFromHex("43494154010100000000000000020000000000000000000000")
    /// CIAT, estate epoch 1, revision 2, one resource "m" epoch 3 revision 4 with `oneBinding` (contract vector).
    static let oneResourceSnapshot = bytesFromHex(
        "43494154010100000000000000020000000000000001000000010000006d030000000000000004000000000000001500000043494d560101000000020000007631020000000102")
    /// CIAT, estate epoch 1, revision 1, no resources: the default estate marker snapshot.
    static let emptySnapshotEstate1Rev1 = bytesFromHex("43494154010100000000000000010000000000000000000000")

    static let trainingTexts = [
        "river stone lamp harbor signal",
        "orchard copper meadow signal river",
        "stone harbor lamp copper orchard",
    ]

    static let stampBytes = Data(HLC(physicalTime: 1_750_000_000_000, logicalCount: 3, nodeID: 7).wireBytes)

    /// Decodes a hex string into bytes. Used for the contract vectors, which are written in hex.
    static func bytesFromHex(_ hex: String) -> Data {
        let characters = Array(hex)
        let pairs = stride(from: 0, to: characters.count, by: 2).map { String(characters[$0..<$0 + 2]) }
        return Data(pairs.compactMap { UInt8($0, radix: 16) })
    }

    // MARK: - Byte helpers for hand-built frames

    static func u32LE(_ value: UInt32) -> [UInt8] {
        (0..<4).map { UInt8((value >> (8 * UInt32($0))) & 0xFF) }
    }

    static func i64LE(_ value: Int64) -> [UInt8] {
        let bits = UInt64(bitPattern: value)
        return (0..<8).map { UInt8((bits >> (8 * UInt64($0))) & 0xFF) }
    }

    /// A u32 length prefix followed by the bytes.
    static func framed(_ bytes: [UInt8]) -> [UInt8] {
        u32LE(UInt32(truncatingIfNeeded: bytes.count)) + bytes
    }

    /// A CIMV frame from raw (version, codec) entries; `declaredCount` overrides the entry count.
    static func bindingsFrame(_ entries: [([UInt8], [UInt8])], declaredCount: UInt32? = nil) -> Data {
        let header: [UInt8] = Array("CIMV".utf8) + [1]
        var frame: [UInt8] = header + u32LE(declaredCount ?? UInt32(truncatingIfNeeded: entries.count))
        for entry in entries {
            frame += framed(entry.0)
            frame += framed(entry.1)
        }
        return Data(frame)
    }

    /// One CIAT resource entry: model ID, epoch, revision and a complete CIMV.
    static func resourceEntry(modelID: String, epoch: Int64, revision: Int64, bindings: [UInt8]) -> [UInt8] {
        framed(Array(modelID.utf8)) + i64LE(epoch) + i64LE(revision) + framed(bindings)
    }

    /// A CIAT frame from raw resource entries; `declaredCount` overrides the entry count.
    static func snapshotFrame(
        estateEpoch: Int64,
        estateRevision: Int64,
        resources: [[UInt8]],
        declaredCount: UInt32? = nil
    ) -> Data {
        let header: [UInt8] = Array("CIAT".utf8) + [1]
        var frame: [UInt8] = header + i64LE(estateEpoch) + i64LE(estateRevision)
        frame += u32LE(declaredCount ?? UInt32(truncatingIfNeeded: resources.count))
        for resource in resources {
            frame += resource
        }
        return Data(frame)
    }

    // MARK: - Error assertions

    /// Asserts `body` throws exactly `expected`.
    func expectCorpusError<T>(
        _ expected: CorpusKitError,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> T
    ) async {
        do {
            _ = try await body()
            Issue.record("expected \(expected), but the call succeeded", sourceLocation: sourceLocation)
        } catch let error as CorpusKitError {
            #expect(error == expected, sourceLocation: sourceLocation)
        } catch {
            Issue.record("expected \(expected), got \(error)", sourceLocation: sourceLocation)
        }
    }

    /// Asserts `body` throws `CorpusKitError.decodingFailure`, whatever its message.
    func expectDecodingFailure<T>(
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> T
    ) async {
        do {
            _ = try await body()
            Issue.record("expected decodingFailure, but the call succeeded", sourceLocation: sourceLocation)
        } catch let error as CorpusKitError {
            guard case .decodingFailure = error else {
                Issue.record("expected decodingFailure, got \(error)", sourceLocation: sourceLocation)
                return
            }
        } catch {
            Issue.record("expected decodingFailure, got \(error)", sourceLocation: sourceLocation)
        }
    }

    /// Asserts `body` throws some error. Used where a storage fault propagates unchanged.
    func expectAnyError<T>(
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> T
    ) async {
        do {
            _ = try await body()
            Issue.record("expected an error, but the call succeeded", sourceLocation: sourceLocation)
        } catch {}
    }

    /// Asserts `body` fails with the injected delete fault for `table`.
    func expectInjectedDelete<T>(
        _ table: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> T
    ) async {
        do {
            _ = try await body()
            Issue.record("expected the delete on \(table) to fail", sourceLocation: sourceLocation)
        } catch let fault as TapFault {
            #expect(fault == .deleteFailed(table: table), sourceLocation: sourceLocation)
        } catch {
            Issue.record("expected TapFault.deleteFailed(\(table)), got \(error)", sourceLocation: sourceLocation)
        }
    }

    // MARK: - Malformed estate rows

    /// Estate-marker rows the structural reader must refuse with a decoding failure.
    enum EstateMalformation: CaseIterable, Sendable {
        case unknownState
        case bootstrapVersionTwo
        case readyWithZeroBootstrap
        case readyWithZeroEpoch
        case readyWithZeroRevision
        case buildingWithZeroEpoch
        case negativeEpoch
        case nonemptyBindings
        case truncatedBindings
        case truncatedSnapshot

        var fixture: CheckpointFixture {
            switch self {
            case .unknownState:
                CheckpointFixture(maintenanceState: "bogus")
            case .bootstrapVersionTwo:
                CheckpointFixture(bootstrapVersion: 2)
            case .readyWithZeroBootstrap:
                CheckpointFixture(bootstrapVersion: 0)
            case .readyWithZeroEpoch:
                CheckpointFixture(accountingEpoch: 0)
            case .readyWithZeroRevision:
                CheckpointFixture(revision: 0)
            case .buildingWithZeroEpoch:
                CheckpointFixture(bootstrapVersion: 0, accountingEpoch: 0, maintenanceState: "building")
            case .negativeEpoch:
                CheckpointFixture(bootstrapVersion: 0, accountingEpoch: -1, maintenanceState: "building")
            case .nonemptyBindings:
                CheckpointFixture(modelVersions: oneBinding)
            case .truncatedBindings:
                CheckpointFixture(modelVersions: Data(emptyBindings.prefix(5)))
            case .truncatedSnapshot:
                CheckpointFixture(snapshot: Data([0x43, 0x49, 0x41]))
            }
        }
    }
}
