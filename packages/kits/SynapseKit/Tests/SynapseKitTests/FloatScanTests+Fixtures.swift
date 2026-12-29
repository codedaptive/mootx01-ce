// FloatScanTests+Fixtures.swift
//
// Byte, distance and top-k helpers of FloatScanTests (FloatScanTests.swift).

import Testing
import Foundation
@testable import SynapseKit

extension FloatScanTests {
    /// The little-endian f32 payload of `v`.
    func bytesOf(_ v: [Float]) -> [UInt8] {
        v.flatMap { x -> [UInt8] in
            withUnsafeBytes(of: x.bitPattern.littleEndian) { Array($0) }
        }
    }

    /// `floatScanDistance` over `probe` and the payload bytes of `candidate`.
    func scanDistance(_ probe: [Float], _ candidate: [UInt8], _ metric: FloatMetric) -> Float {
        probe.withUnsafeBufferPointer { lanes in
            candidate.withUnsafeBytes { bytes in
                floatScanDistance(probe: lanes, bytes: bytes, metric: metric)
            }
        }
    }

    /// Offer one candidate to `top`, its payload given as bytes.
    func offer(
        _ top: inout FloatScanTopK, _ distance: Float, _ payload: [UInt8],
        _ itemID: String, _ vectorIndex: UInt32
    ) {
        payload.withUnsafeBytes { bytes in
            top.offer(distance: distance, payload: bytes, itemID: itemID, vectorIndex: vectorIndex)
        }
    }
}
