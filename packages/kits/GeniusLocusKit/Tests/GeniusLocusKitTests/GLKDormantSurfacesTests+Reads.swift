// GLKDormantSurfacesTests+Reads.swift
// GLKDormantSurfacesTests: temporal reads and the maintenance-accessor bundle (suite declared in GLKDormantSurfacesTests.swift).

import Testing
import SubstrateTypes
import SubstrateML
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLKDormantSurfacesTests {
    @Test("glkFingerprintsCaptured: estateNotOpen for closed handle")
    func fingerprintsCapturedUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        do {
            _ = try await kit.glkFingerprintsCaptured(
                in: handle, window: Self.captureNow...Self.captureNow, now: Self.captureNow)
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }

    @Test("glkFingerprintBitSeries: estateNotOpen for closed handle")
    func fingerprintBitSeriesUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        do {
            _ = try await kit.glkFingerprintBitSeries(
                in: handle, bit: 0,
                bucketSeconds: 60, bucketCount: 1,
                endingAt: Self.captureNow, now: Self.captureNow)
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }

    @Test("glkFingerprintsCaptured(in:window:now:) returns the drawers captured in the window")
    func fingerprintsCapturedAtInstantCountsTheWindow() async throws {
        let (kit, handle) = try await makeKit()
        for offset in [0.0, 100, 200] {
            _ = try await kit.capture(handle, captureFrame(content: "fp-\(offset)", room: "study"),
                                      now: Self.captureNow.addingTimeInterval(offset))
        }
        let window = Self.captureNow.addingTimeInterval(50)...Self.captureNow.addingTimeInterval(250)
        let fingerprints = try await kit.glkFingerprintsCaptured(
            in: handle, window: window, now: Self.captureNow.addingTimeInterval(300))
        #expect(fingerprints.count == 2)
    }

    @Test("glkFingerprintBitSeries(...now:) marks only the bucket holding a drawer with the bit set")
    func fingerprintBitSeriesAtInstantMarksTheCaptureBucket() async throws {
        let (kit, handle) = try await makeKit()
        let drawer = try await kit.capture(handle, captureFrame(content: "rhythm", room: "study"),
                                           now: Self.captureNow.addingTimeInterval(30))
        let fingerprint = EstateFingerprintFamilies(estateUUID: handle.estateUUID.uuidString)
            .fingerprint(of: drawer)
        let bits = (0..<256).map { bit in
            let block = [fingerprint.block0, fingerprint.block1, fingerprint.block2, fingerprint.block3][bit / 64]
            return (block >> UInt64(bit % 64)) & 1 != 0
        }
        let setBit = try #require(bits.firstIndex(of: true))
        let clearBit = try #require(bits.firstIndex(of: false))
        let cases: [(bit: Int, expected: [Bool])] = [
            (setBit, [false, true, false]),
            (clearBit, [false, false, false]),
        ]
        for row in cases {
            let series = try await kit.glkFingerprintBitSeries(
                in: handle, bit: row.bit, bucketSeconds: 60, bucketCount: 3,
                endingAt: Self.captureNow.addingTimeInterval(120),
                now: Self.captureNow.addingTimeInterval(120))
            #expect(series == row.expected, "bit \(row.bit)")
        }
    }

    // MARK: - Maintenance-accessor bundle (board items 4b/4d)

    private func captureFrame(content: String, room: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("004"),
            addedBy: "dormant-surfaces-tests",
            embeddingModelID: "model-v1"
        )
    }

    @Test("allDrawers(in:limit:) caps the read; nil reads the full corpus")
    func allDrawersBoundedCapsTheRead() async throws {
        let (kit, handle) = try await makeKit()
        for i in 0..<5 {
            _ = try await kit.capture(handle, captureFrame(content: "c\(i)", room: "study"), now: Self.captureNow.addingTimeInterval(TimeInterval(i)))
        }
        let two = try await kit.allDrawers(in: handle, limit: 2)
        #expect(two.count == 2, "limit caps the read at 2 rows")
        let all = try await kit.allDrawers(in: handle, limit: nil)
        #expect(all.count == 5, "nil reads the full corpus")
    }

    @Test("allDrawers(in:limit:): estateNotOpen for closed handle")
    func allDrawersBoundedUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        do {
            _ = try await kit.allDrawers(in: handle, limit: 1)
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }

    @Test("roomLevelFingerprints(in:) returns a real aggregate after capture")
    func roomLevelFingerprintsReturnsAggregate() async throws {
        let (kit, handle) = try await makeKit()
        _ = try await kit.capture(handle, captureFrame(content: "alpha", room: "study"), now: Self.captureNow)
        let entries = try await kit.roomLevelFingerprints(in: handle)
        #expect(!entries.isEmpty, "a captured drawer populates a room-level fingerprint")
        let study = entries.first { $0.room == "study" }
        #expect(study != nil, "the captured room appears as a container")
    }

    @Test("roomLevelFingerprints(in:): estateNotOpen for closed handle")
    func roomLevelFingerprintsUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        do {
            _ = try await kit.roomLevelFingerprints(in: handle)
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }
}
