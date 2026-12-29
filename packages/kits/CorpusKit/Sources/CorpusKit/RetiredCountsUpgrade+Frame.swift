// RetiredCountsUpgrade+Frame.swift
// Classifies one counts row by the frozen codec-1 frame grammar.

import Foundation

extension RetiredCountsUpgrade {
    internal static func classify(model: String, version: String, bytes: Data)
        -> (CorpusCountsUpgradeClassification, CorpusCountsUpgradeReason) {
        if (model == ri || model == lsa), version == "1.1.0" {
            return (.preserved, .currentGeneration)
        }
        guard (model == ri || model == lsa), version == "1.0.0" else {
            return (.preserved, .unsupportedIdentity)
        }
        guard !bytes.isEmpty else { return (.preserved, .sentinel) }
        let raw = Array(bytes)
        guard raw.count >= 5 else { return (.preserved, .malformedFrame) }
        let magic = Array((model == ri ? "RICT" : "LSAC").utf8)
        guard Array(raw.prefix(4)) == magic, raw[4] == 1 else {
            return (.preserved, .unsupportedFormat)
        }
        // Byte-level evidence cannot distinguish a custom writer that emits the
        // exact stock key and complete stock frame. No broader provenance is claimed.
        do {
            try validate(raw, model: model, version: version)
            return model == ri ? (.ownedRetiredRI, .stockRetiredRI) : (.ownedRetiredLSA, .stockRetiredLSA)
        } catch let error as FrameError {
            return (.preserved, error.reason)
        } catch {
            return (.preserved, .malformedFrame)
        }
    }

    private enum FrameError: Error {
        case malformedFrame
        case identityMismatch
        case seedMismatch

        var reason: CorpusCountsUpgradeReason {
            switch self {
            case .malformedFrame: .malformedFrame
            case .identityMismatch: .identityMismatch
            case .seedMismatch: .seedMismatch
            }
        }
    }

    // Frozen grammar: magic + 0x01, length-prefixed UTF-8 model/version,
    // little-endian u64 seed, then RI's term->2048-f32 map; LSA instead has
    // a u32 document count and term->dense vocabulary index map (not df).
    // Map keys are strictly UTF-8-byte sorted. Zero-term frames are valid.
    private static func validate(_ bytes: [UInt8], model: String, version: String) throws {
        var reader = FrozenReader(bytes: bytes)
        let embeddedModel = try reader.string()
        let embeddedVersion = try reader.string()
        guard embeddedModel == Array(model.utf8), embeddedVersion == Array(version.utf8) else {
            throw FrameError.identityMismatch
        }
        // Historical stock seeds encode RI_V1_MX and LSA_V1_M respectively.
        let expectedSeed: UInt64 = model == ri ? 0x5249_5F56_315F_4D58 : 0x4C53_415F_5631_5F4D
        guard try reader.u64() == expectedSeed else { throw FrameError.seedMismatch }
        if model == lsa { _ = try reader.u32() }
        guard let count = Int(exactly: try reader.u32()), count <= reader.remaining / 8 else {
            throw FrameError.malformedFrame
        }
        // The buffer bounds the loop and every allocation; a claimed length
        // never reserves memory before its bytes have been proven present.
        var previous: [UInt8]?
        var indices = Set<Int>()
        for _ in 0..<count {
            let term = try reader.string()
            if let previous, !previous.lexicographicallyPrecedes(term) {
                throw FrameError.malformedFrame
            }
            previous = term
            let value = try reader.u32()
            if model == ri {
                guard value == 2048, reader.remaining >= 2048 * 4 else {
                    throw FrameError.malformedFrame
                }
                for _ in 0..<2048 {
                    guard Float(bitPattern: try reader.u32()).isFinite else {
                        throw FrameError.malformedFrame
                    }
                }
            } else {
                guard let index = Int(exactly: value), index < count,
                      indices.insert(index).inserted else { throw FrameError.malformedFrame }
            }
        }
        guard reader.remaining == 0 else { throw FrameError.malformedFrame }
    }

    private struct FrozenReader {
        let bytes: [UInt8]
        var cursor = 5
        var remaining: Int { bytes.count - cursor }

        mutating func u32() throws -> UInt32 {
            guard remaining >= 4 else { throw FrameError.malformedFrame }
            var value: UInt32 = 0
            for i in 0..<4 { value |= UInt32(bytes[cursor + i]) << (8 * i) }
            cursor += 4
            return value
        }

        mutating func u64() throws -> UInt64 {
            guard remaining >= 8 else { throw FrameError.malformedFrame }
            var value: UInt64 = 0
            for i in 0..<8 { value |= UInt64(bytes[cursor + i]) << (8 * i) }
            cursor += 8
            return value
        }

        mutating func string() throws -> [UInt8] {
            guard let length = Int(exactly: try u32()), length <= remaining else {
                throw FrameError.malformedFrame
            }
            let value = Array(bytes[cursor..<cursor + length])
            guard String(bytes: value, encoding: .utf8) != nil else { throw FrameError.malformedFrame }
            cursor += length
            return value
        }
    }
}
