// AmbientSampleRow.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

public struct AmbientSampleRow: Sendable {
    public let rowId: RowId
    public let captureHLC: HLC
    public let streamSource: UInt8        // bitmap field p06
    public let fingerprint: Fingerprint256
    public let lattice: LatticeAnchor
    public let payload: Data              // stream-specific encoded data

    public init(rowId: RowId,
                captureHLC: HLC,
                streamSource: UInt8,
                fingerprint: Fingerprint256,
                lattice: LatticeAnchor,
                payload: Data) {
        self.rowId = rowId
        self.captureHLC = captureHLC
        self.streamSource = streamSource
        self.fingerprint = fingerprint
        self.lattice = lattice
        self.payload = payload
    }
}
