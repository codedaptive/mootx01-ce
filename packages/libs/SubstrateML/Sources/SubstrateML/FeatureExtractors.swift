// FeatureExtractors.swift
//
// Per-stream feature extractors per cookbook § 3.9.
//
// Each ambient stream produces stream-specific samples. The
// substrate's job is to encode each sample as an AmbientSampleRow
// whose Fingerprint256 is computed under the estate's hyperplane
// family and whose LatticeAnchor places it in the Universal
// Decimal Classification.
//
// Five streams are first-class:
//
//   HealthKit          biometric measurements (steps, heart rate,
//                      active energy, etc.)
//   CoreLocation       device location samples (lat/lon/alt with
//                      speed, course, accuracy)
//   EventKit           calendar events (title, dates, attendees,
//                      location, calendar)
//   ScreenTime         app usage windows (bundle, category,
//                      seconds, pickups, notifications)
//   SystemTelemetry    OS-level signals (CPU, memory, disk,
//                      network, battery, thermal)
//
// The OS-bound capture loop lives in ARIA_iOS and ARIA_MacOS;
// only the substrate-side encoding logic lives here. Each
// extractor is pure: given a (Sample, HLC, RowId), it computes
// a deterministic AmbientSampleRow.
//
// Subhash composition: each stream packs its sample fields into
// four 64-bit subhashes that feed the four-block fingerprint
// (§ 5.4). Subhash choices are stream-specific but consistent
// across estate versions (§ I-17 invariant).
//
// Used by:
//   § 3.9    Ambient stream taxonomy (this file)
//   § 5.4    Four-block fingerprint composition
//   § 11.3   recall_by_lattice over ambient rows
//   § 15.1 rule 4 (anomaly standing signal over streams)

import Foundation
import SubstrateTypes

// FNV-1a is defined in SubstrateTypes/FNV.swift; callers use `FNV.hash64`.
// The bare prime `0x100000001B3` the extractors use is the FNV-1a 64-bit prime,
// applied as a custom mixing constant rather than as part of a string hash.

// MARK: - Payload helper

internal func encodePayload(_ dict: [String: String]) -> Data {
    // Canonical key-sorted, length-prefixed binary encoding so
    // payload bytes are deterministic across runs.
    var out = Data()
    let sortedKeys = dict.keys.sorted()
    for k in sortedKeys {
        let kBytes = Array(k.utf8)
        let vBytes = Array(dict[k]!.utf8)
        var kLen = UInt32(kBytes.count).bigEndian
        var vLen = UInt32(vBytes.count).bigEndian
        out.append(Data(bytes: &kLen, count: 4))
        out.append(contentsOf: kBytes)
        out.append(Data(bytes: &vLen, count: 4))
        out.append(contentsOf: vBytes)
    }
    return out
}
