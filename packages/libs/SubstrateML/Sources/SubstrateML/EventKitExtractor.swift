// EventKitExtractor.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

public struct EventKitExtractor {
    let hyperplanes: [HyperplaneFamily]

    public init(hyperplanes: [HyperplaneFamily]) {
        self.hyperplanes = hyperplanes
    }

    public func extract(_ s: EventKitSample,
                        hlc: HLC,
                        rowId: RowId) -> AmbientSampleRow {
        var subhashes = Array<UInt64>(repeating: 0, count: 4)
        subhashes[0] = FNV.hash64(s.title)
        subhashes[1] = UInt64(bitPattern: FeatureNarrowing.int64(s.startDate * 1000))
        subhashes[2] = FNV.hash64(s.calendarIdentifier)
        // Attendee set order-independent (sort before hash)
        var attHash: UInt64 = 0xCBF29CE484222325
        for a in s.attendees.sorted() {
            attHash = (attHash ^ FNV.hash64(a)) &* 0x100000001B3
        }
        subhashes[3] = attHash
        let fp = SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: hyperplanes)
        return AmbientSampleRow(rowId: rowId,
                                captureHLC: hlc,
                                streamSource: StreamSourceFlag.eventkit.rawValue,
                                fingerprint: fp,
                                lattice: .udc("65.012.4"),
                                // No human-readable payload — fingerprint carries all
                                // recall-relevant signal for this stream.
                                payload: Data())
    }
}
