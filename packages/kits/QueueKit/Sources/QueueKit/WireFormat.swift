// WireFormat.swift
//
// Job filenames, the sortable HLC, and the canonical JSON encoder and strict decoder.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - Filename encoding (SPEC I-4, C-7)

public enum WireFormat {
    /// Build the canonical filename for a job: sortable HLC, stream, job id
    /// (SPEC I-4).
    public static func filename(for job: Job) -> String {
        let hlc = sortableHLC(job.submittedAt)
        return "\(hlc)-\(job.streamID.rawValue)-\(job.id.rawValue)"
    }

    /// Format an HLC as
    /// `{physicalTime:016d}-{logicalCount:08d}-{nodeID_unsigned:010d}`, the
    /// lexicographically sortable HLC of SPEC I-4.
    public static func sortableHLC(_ hlc: HLC) -> String {
        let phys = String(format: "%016lld", hlc.physicalTime)
        let logical = String(format: "%08d", hlc.logicalCount)
        let node = String(
            format: "%010u", UInt32(bitPattern: hlc.nodeID))
        return "\(phys)-\(logical)-\(node)"
    }

    /// Canonical JSON encoder used for both job and signal files.
    /// Sorted keys and no extra whitespace keep the output byte-stable across
    /// implementations.
    public static let encoder: JSONEncoder = {
        let e = JSONEncoder()
        e.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        return e
    }()

    /// Decoder for job and signal files and stored extensions. Every decode
    /// first runs the strict pre-scan (`WireJSONScan`, QUEUEKIT_SPEC C-9): a
    /// trailing comma, a byte-order mark, UTF-16 or UTF-32 input and any other
    /// form that is not strict JSON in UTF-8 are refused with a
    /// `DecodingError`, and an
    /// extension number reads as an integer only when written as one.
    public static let decoder: JSONDecoder = StrictWireJSONDecoder()
}
