// FDCSemanticRanker.swift
// Over 150 lines: `init`, `decodeModel` and `rank` read the private model tables and checks.
//
// Deterministic integer inference for the sparse FDC semantic-ranker model.
// The build tool emits a feature-major CSR matrix. Runtime text features use
// byte-defined ASCII tokenization and FNV-1a hashing, with no floating-point
// math, so feature IDs, scores, and top-k order are deterministic.

import Foundation
import SubstrateKernel

public struct FDCSemanticRanker: Sendable {
    private static let magic = Array("FDCSMR1\0".utf8)
    private static let featureSchema = "ascii-word-bigram-affix-fnv1a-v1"

    public let metadata: Metadata
    private let offsets: [UInt32]
    private let codeIndices: [UInt16]
    private let weights: [UInt8]

    /// Decodes the metadata JSON and the binary model, and returns nil when any
    /// check fails. The metadata must decode and pass its invariants (feature
    /// schema, feature and code counts, entry count, positive norms). The model
    /// size must match the metadata counts, and the SubstrateKernel SHA-256 of
    /// `modelData` must equal `metadata.modelSHA256`. The layout must pass
    /// `decodeModel`'s checks.
    public init?(metadataData: Data, modelData: Data) {
        guard let metadata = try? JSONDecoder().decode(Metadata.self, from: metadataData),
              metadata.featureSchema == Self.featureSchema,
              metadata.featureCount > 0,
              metadata.featureCount <= 1_048_576,
              metadata.featureCount.nonzeroBitCount == 1,
              metadata.codeCount == metadata.codes.count,
              metadata.codeCount == metadata.norms.count,
              metadata.codeCount <= Int(UInt16.max),
              metadata.entryCount > 0,
              metadata.entryCount <= Int(UInt32.max),
              metadata.norms.allSatisfy({ $0 > 0 }),
              Self.expectedModelSize(
                featureCount: metadata.featureCount,
                entryCount: metadata.entryCount) == modelData.count,
              Self.sha256Hex(modelData) == metadata.modelSHA256 else { return nil }

        guard let model = Self.decodeModel(
            modelData, featureCount: metadata.featureCount,
            codeCount: metadata.codeCount, entryCount: metadata.entryCount
        ) else { return nil }

        self.metadata = metadata
        self.offsets = model.offsets
        self.codeIndices = model.codeIndices
        self.weights = model.weights
    }

    /// Decodes and validates the little-endian CSR layout. Internal so tests can
    /// reach layout checks that `init?` gates behind model size and SHA-256 checks.
    static func decodeModel(
        _ modelData: Data, featureCount: Int, codeCount: Int, entryCount: Int
    ) -> (offsets: [UInt32], codeIndices: [UInt16], weights: [UInt8])? {
        guard featureCount >= 0, codeCount >= 0, entryCount >= 0,
              Self.expectedModelSize(featureCount: featureCount, entryCount: entryCount)
                == modelData.count else { return nil }

        return modelData.withUnsafeBytes { (bytes: UnsafeRawBufferPointer)
            -> (offsets: [UInt32], codeIndices: [UInt16], weights: [UInt8])? in
            // Exact size validation bounds every read and rejects trailing bytes.
            // Buffer-relative offsets also work for Data slices with nonzero startIndex.
            // Data storage need not be aligned; every integer is encoded little-endian.
            // UInt32 and UInt16 both fit in Int on the supported 64-bit platforms.
            guard bytes.prefix(Self.magic.count).elementsEqual(Self.magic),
                  Int(UInt32(littleEndian: bytes.loadUnaligned(fromByteOffset: 8, as: UInt32.self)))
                    == featureCount,
                  Int(UInt32(littleEndian: bytes.loadUnaligned(fromByteOffset: 12, as: UInt32.self)))
                    == codeCount,
                  Int(UInt32(littleEndian: bytes.loadUnaligned(fromByteOffset: 16, as: UInt32.self)))
                    == entryCount else { return nil }

            var offsets: [UInt32] = []
            offsets.reserveCapacity(featureCount + 1)
            for index in 0...featureCount {
                let value = UInt32(littleEndian: bytes.loadUnaligned(
                    fromByteOffset: 20 + index * 4, as: UInt32.self))
                if let previous = offsets.last, value < previous { return nil }
                offsets.append(value)
            }
            guard offsets.first == 0,
                  offsets.last.map({ Int($0) }) == entryCount else { return nil }

            let indicesStart = 20 + (featureCount + 1) * 4
            var codeIndices: [UInt16] = []
            codeIndices.reserveCapacity(entryCount)
            for index in 0..<entryCount {
                let value = UInt16(littleEndian: bytes.loadUnaligned(
                    fromByteOffset: indicesStart + index * 2, as: UInt16.self))
                guard Int(value) < codeCount else { return nil }
                codeIndices.append(value)
            }
            let weights = Array(bytes[(indicesStart + entryCount * 2)..<bytes.count])
            guard !weights.contains(0) else { return nil }
            return (offsets, codeIndices, weights)
        }
    }

    public func rank(_ text: String, limit: Int = 8) -> [FDCSemanticCandidate] {
        guard limit > 0 else { return [] }
        let features = Self.features(text, dimension: metadata.featureCount)
        guard !features.isEmpty else { return [] }

        var scores = [Int64](repeating: 0, count: metadata.codeCount)
        var matched = [Int](repeating: 0, count: metadata.codeCount)
        for feature in features {
            let start = Int(offsets[feature])
            let end = Int(offsets[feature + 1])
            guard start < end else { continue }
            for index in start..<end {
                let codeIndex = Int(codeIndices[index])
                scores[codeIndex] += Int64(weights[index])
                matched[codeIndex] += 1
            }
        }

        var candidates: [FDCSemanticCandidate] = []
        candidates.reserveCapacity(metadata.codeCount)
        for index in 0..<metadata.codeCount where scores[index] > 0 {
            let normalized = scores[index] * 1_000_000 / Int64(metadata.norms[index])
            candidates.append(FDCSemanticCandidate(
                code: metadata.codes[index],
                score: normalized,
                matchedFeatures: matched[index]))
        }
        candidates.sort {
            if $0.score != $1.score { return $0.score > $1.score }
            if $0.matchedFeatures != $1.matchedFeatures {
                return $0.matchedFeatures > $1.matchedFeatures
            }
            return $0.code < $1.code
        }
        return Array(candidates.prefix(limit))
    }

    private static func sha256Hex(_ data: Data) -> String {
        SHA256.hash(Array(data)).map { String(format: "%02x", $0) }.joined()
    }

    private static func expectedModelSize(featureCount: Int, entryCount: Int) -> Int? {
        let (offsetCount, offsetOverflow) = featureCount.addingReportingOverflow(1)
        let (offsetBytes, offsetByteOverflow) = offsetCount.multipliedReportingOverflow(by: 4)
        let (postingBytes, postingOverflow) = entryCount.multipliedReportingOverflow(by: 3)
        let (headerAndOffsets, firstAddOverflow) = 20.addingReportingOverflow(offsetBytes)
        let (total, secondAddOverflow) = headerAndOffsets.addingReportingOverflow(postingBytes)
        guard !offsetOverflow, !offsetByteOverflow, !postingOverflow,
              !firstAddOverflow, !secondAddOverflow else { return nil }
        return total
    }
}
