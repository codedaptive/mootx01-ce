// SHA256.swift
//
// SHA-256 content-hash primitive for the substrate.
//
// Per the centralization rule (cookbook F18): content addressing is a
// math atomic and lives in SubstrateKernel (SubstrateLib consumes
// it for its AuditGate). The audit-log content ID (cookbook §5.1 —
// entries are content-addressed by SHA-256 over their wire encoding)
// hashes through this one implementation, so every kit that content-
// addresses an audit entry produces identical IDs and the G-Set
// deduplicates correctly across replicas and tiers.
//
// Dependency-free FIPS 180-4 SHA-256. The NIST published vectors, the RFC 6234
// vectors expressible through the byte API and the audit content-ID preimage
// vector are checked in SHA256Tests; the length sweep 0 to 200 and the 3,890,000-byte
// digest are checked in SHA256SweepTests. A change to this output changes every audit content ID built on it, so those vectors are the tripwire.
//
// Kept whole (over 150 lines): `hash` reads the private `roundConstants` and calls the private `compress`.

import Foundation

/// FIPS 180-4 SHA-256. Pure, dependency-free, deterministic.
public enum SHA256 {

    // Round constants: the first 32 bits of the fractional parts of the
    // cube roots of the first 64 primes (FIPS 180-4 §4.2.2). This immutable
    // table is shared across calls and contains no message-derived data.
    private static let roundConstants: [UInt32] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5,
        0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
        0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
        0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
        0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ]

    /// Hash `bytes`, returning the 32-byte digest.
    ///
    /// Full blocks are borrowed from `bytes`; only the final partial block and
    /// padding are copied into a private 128-byte tail buffer. That buffer, the
    /// 64-word message schedule and the eight-word chaining state are wiped with
    /// `secureZero` before return. Caller-owned `bytes` and the returned digest
    /// are not wiped. Scalar working variables and round temporaries are not
    /// wiped; the shared round constants contain no message-derived data.
    public static func hash(_ bytes: [UInt8]) -> [UInt8] {
        // FDC model loading hashes about 3.9 MB per test process. At -Onone,
        // per-element Array subscripts incur generic calls, bounds checks and
        // uniqueness checks. Borrow each buffer once and use pointers in the
        // block loop, retaining secureZero for every private derived buffer.
        var tail = [UInt8](repeating: 0, count: 128)
        var w = [UInt32](repeating: 0, count: 64)
        // Initial hash value: the first 32 bits of the fractional parts of the
        // square roots of the first 8 primes (FIPS 180-4 §5.3.3).
        var h: [UInt32] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
            0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
        ]
        // Run after all pointer borrows end. These arrays never grow or share
        // their storage, so no message-holding allocation escapes the wipe.
        defer {
            secureZero(&tail)
            secureZero(&w)
            secureZero(&h)
        }
        var out = [UInt8](repeating: 0, count: 32)
        let remainder = bytes.count % 64
        let fullByteCount = bytes.count - remainder
        let bitLen = UInt64(bytes.count) &* 8
        // The marker and eight-byte bit length fit in one tail block only
        // when the remainder is at most 55 bytes (FIPS 180-4 §5.1.1).
        let tailByteCount = remainder < 56 ? 64 : 128
        w.withUnsafeMutableBufferPointer { schedule in
            h.withUnsafeMutableBufferPointer { state in
                roundConstants.withUnsafeBufferPointer { constants in
                    bytes.withUnsafeBufferPointer { input in
                        tail.withUnsafeMutableBufferPointer { padding in
                            // All private buffers and the constant table are
                            // nonempty. Input is dereferenced only when a full
                            // block or a nonempty remainder exists.
                            let wp = schedule.baseAddress!
                            let hp = state.baseAddress!
                            let kp = constants.baseAddress!
                            let tp = padding.baseAddress!
                            var offset = 0
                            while offset < fullByteCount {
                                compress(input.baseAddress!.advanced(by: offset), wp, hp, kp)
                                offset += 64
                            }
                            if remainder > 0 {
                                tp.update(from: input.baseAddress!.advanced(by: fullByteCount),
                                          count: remainder)
                            }
                            tp[remainder] = 0x80
                            var i = 0
                            while i < 8 {
                                tp[tailByteCount - 8 + i] = UInt8(truncatingIfNeeded: bitLen >> (56 - i * 8))
                                i += 1
                            }
                            compress(UnsafePointer(tp), wp, hp, kp)
                            if tailByteCount == 128 {
                                compress(UnsafePointer(tp.advanced(by: 64)), wp, hp, kp)
                            }
                            out.withUnsafeMutableBufferPointer { digest in
                                let op = digest.baseAddress!
                                var i = 0
                                while i < 8 {
                                    let word = hp[i]
                                    op[i * 4] = UInt8(truncatingIfNeeded: word >> 24)
                                    op[i * 4 + 1] = UInt8(truncatingIfNeeded: word >> 16)
                                    op[i * 4 + 2] = UInt8(truncatingIfNeeded: word >> 8)
                                    op[i * 4 + 3] = UInt8(truncatingIfNeeded: word)
                                    i += 1
                                }
                            }
                        }
                    }
                }
            }
        }
        return out
    }

    // Each caller supplies a complete 64-byte block, a 64-word schedule,
    // eight state words and 64 constants, with disjoint mutable storage.
    // The loops below stay within those bounds. Unaligned big-endian loads
    // avoid any alignment assumption about the caller's byte storage.
    private static func compress(_ block: UnsafePointer<UInt8>,
                                 _ w: UnsafeMutablePointer<UInt32>,
                                 _ h: UnsafeMutablePointer<UInt32>,
                                 _ k: UnsafePointer<UInt32>) {
        let raw = UnsafeRawPointer(block)
        var i = 0
        while i < 16 {
            w[i] = raw.loadUnaligned(fromByteOffset: i * 4, as: UInt32.self).bigEndian
            i += 1
        }
        // Every block overwrites all 64 words before the compression rounds;
        // schedule storage is reused without reading any prior block's words.
        // Fixed-count masking shifts express the FIPS rotations directly:
        // every count is in 1...31, so masking does not change the result and
        // avoids generic non-masking shift paths and rotate calls at -Onone.
        while i < 64 {
            let x = w[i - 15]
            let y = w[i - 2]
            let s0 = ((x &>> 7) | (x &<< 25)) ^ ((x &>> 18) | (x &<< 14)) ^ (x &>> 3)
            let s1 = ((y &>> 17) | (y &<< 15)) ^ ((y &>> 19) | (y &<< 13)) ^ (y &>> 10)
            w[i] = w[i - 16] &+ s0 &+ w[i - 7] &+ s1
            i += 1
        }
        var a = h[0], b = h[1], c = h[2], d = h[3]
        var e = h[4], f = h[5], g = h[6], hh = h[7]
        i = 0
        while i < 64 {
            let S1 = ((e &>> 6) | (e &<< 26)) ^ ((e &>> 11) | (e &<< 21)) ^ ((e &>> 25) | (e &<< 7))
            let ch = (e & f) ^ (~e & g)
            let t1 = hh &+ S1 &+ ch &+ k[i] &+ w[i]
            let S0 = ((a &>> 2) | (a &<< 30)) ^ ((a &>> 13) | (a &<< 19)) ^ ((a &>> 22) | (a &<< 10))
            let mj = (a & b) ^ (a & c) ^ (b & c)
            let t2 = S0 &+ mj
            hh = g
            g = f
            f = e
            e = d &+ t1
            d = c
            c = b
            b = a
            a = t1 &+ t2
            i += 1
        }
        h[0] = h[0] &+ a
        h[1] = h[1] &+ b
        h[2] = h[2] &+ c
        h[3] = h[3] &+ d
        h[4] = h[4] &+ e
        h[5] = h[5] &+ f
        h[6] = h[6] &+ g
        h[7] = h[7] &+ hh
    }

}
