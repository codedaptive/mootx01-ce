import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes
import CognitionKit

extension RecipeEstateReadsFake {
    package func mineAprioriRules(estate: EstateHandle, thresholds: AprioriThresholds) async throws -> [AprioriRule] {
        calls.append("mineAprioriRules: \(estate.estateUUID) \(thresholds)")
        guard let apriori else { throw FakeUnscripted(verb: "mineAprioriRules") }
        return try await apriori(estate, thresholds)
    }

    package func glkFingerprintsCaptured(in handle: EstateHandle, window: ClosedRange<Date>, now: Date) async throws -> [Fingerprint256] {
        calls.append("glkFingerprintsCaptured: \(handle.estateUUID) \(window) now: \(now.timeIntervalSince1970)")
        guard let fingerprints else { throw FakeUnscripted(verb: "glkFingerprintsCaptured") }
        return try await fingerprints(handle, window)
    }

    package func glkFingerprintBitSeries(in handle: EstateHandle, bit: Int, bucketSeconds: Int, bucketCount: Int, endingAt: Date, now: Date) async throws -> [Bool] {
        calls.append("glkFingerprintBitSeries: \(handle.estateUUID) \(bit) \(bucketSeconds) \(bucketCount) \(endingAt) now: \(now.timeIntervalSince1970)")
        guard let bitSeries else { throw FakeUnscripted(verb: "glkFingerprintBitSeries") }
        return try await bitSeries(handle, bit, bucketSeconds, bucketCount, endingAt)
    }

    package func glkEventLagPairs(in handle: EstateHandle, window: ClosedRange<Date>, lagBuckets: [Int], allowedRowIDs: Set<String>?) async throws -> [TemporalAuditEntry] {
        calls.append("glkEventLagPairs: \(handle.estateUUID) \(window) \(lagBuckets) \(String(describing: allowedRowIDs))")
        guard let lagPairs else { throw FakeUnscripted(verb: "glkEventLagPairs") }
        return try await lagPairs(handle, window, lagBuckets, allowedRowIDs)
    }

    package func glkDrawerIDsForEventTimeWindow(in handle: EstateHandle, window: ClosedRange<Date>) async throws -> Set<String> {
        calls.append("glkDrawerIDsForEventTimeWindow: \(handle.estateUUID) \(window)")
        guard let windowIDs else { throw FakeUnscripted(verb: "glkDrawerIDsForEventTimeWindow") }
        return try await windowIDs(handle, window)
    }

    package func allDrawers(in handle: EstateHandle, hydrationLevel: HydrationLevel, limit: Int?) async throws -> [Drawer] {
        calls.append("allDrawers: \(handle.estateUUID) \(hydrationLevel) \(String(describing: limit))")
        guard let drawers else { throw FakeUnscripted(verb: "allDrawers") }
        return try await drawers(handle, hydrationLevel, limit)
    }

    package func glkCalibrationCurve(for handle: EstateHandle, modelID: String) async throws -> MatrixCalibrationCurve? {
        calls.append("glkCalibrationCurve: \(handle.estateUUID) \(modelID)")
        throw FakeUnscripted(verb: "glkCalibrationCurve")
    }

    package func querySignal(_ handle: EstateHandle, _ request: SignalReadRequest) async throws -> SignalReadResult {
        calls.append("querySignal: \(handle.estateUUID) \(request)")
        guard let signal else { throw FakeUnscripted(verb: "querySignal") }
        return try await signal(handle, request)
    }
}
