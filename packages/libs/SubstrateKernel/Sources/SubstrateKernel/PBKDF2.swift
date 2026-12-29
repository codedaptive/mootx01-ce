// PBKDF2.swift
//
// RFC 8018 §5.2 PBKDF2-HMAC-SHA256, built over GrantHKDF.hmac, the module's one
// HMAC-SHA256, so the derivation has no platform crypto dependency. Output is
// checked against the RFC 7914 §11 vectors and further PBKDF2-HMAC-SHA256
// vectors in PBKDF2Tests (vector 2 in PBKDF2Vector2Tests).
//
// The RFC 8018 §5.2 construction, with hLen = 32:
//
//   l    = ceil(dkLen / 32)
//   U_1  = HMAC(P, S || INT_32_BE(i))
//   U_j  = HMAC(P, U_{j-1})            for j = 2 ... c
//   T_i  = U_1 xor U_2 xor ... xor U_c
//   DK   = T_1 || T_2 || ... || T_l truncated to dkLen bytes
//
// dkLen may be at most (2^32 - 1) * 32 bytes (§5.2 step 1, "derived key too
// long"), and c must be at least 1.
//
// Wiping: every U, every T, the S || INT_32_BE(i) block input and the
// accumulator are wiped with `secureZero` once no longer needed, except the
// accumulator when dkLen is a whole number of 32-byte blocks: it is then the
// returned key. The password, the salt and the returned key are caller-owned
// and not wiped.

import Foundation

/// RFC 8018 PBKDF2-HMAC-SHA256. Pure, dependency-free, deterministic.
///
/// Secret intermediates are wiped with `secureZero` once they are no longer
/// needed: every U_j, every T_i, each S || INT_32_BE(i) block input, and the
/// accumulator, except when `outputByteCount` is a whole number of 32-byte
/// blocks: the accumulator is then the returned key and is not wiped. Buffers
/// are reserved at their final size up front, so no append reallocates and
/// frees a secret-holding buffer unwiped.
///
/// Caller-owned inputs (`password`, `salt`) are never wiped, and the Swift
/// runtime may hold copies of them. The returned key is caller-owned; this
/// module cannot wipe it.
public enum PBKDF2 {

    /// RFC 8018 §5.2 step 1: the largest dkLen, (2^32 - 1) * hLen with hLen = 32.
    private static let maxOutputByteCount = 137_438_953_440

    /// HMAC-SHA256 output length, hLen.
    private static let blockByteCount = 32

    /// Derive `outputByteCount` bytes from `password` and `salt` with
    /// `iterations` rounds of PBKDF2-HMAC-SHA256 (RFC 8018 §5.2).
    ///
    /// - Returns: exactly `outputByteCount` bytes of derived key, or `nil`,
    ///   before anything is allocated, when `iterations` is 0,
    ///   `outputByteCount` is 0 or negative, or `outputByteCount` exceeds
    ///   137_438_953_440 ((2^32 - 1) * 32, RFC 8018 §5.2 step 1). The returned
    ///   array is caller-owned and this function cannot wipe it.
    ///
    /// Wiping: every U, every T, each block input and the accumulator are
    /// wiped; the accumulator is not wiped when it is itself the returned key
    /// (`outputByteCount` a whole number of 32-byte blocks). `password` and
    /// `salt` are borrowed and not wiped.
    public static func deriveKey(
        password: [UInt8],
        salt: [UInt8],
        iterations: UInt32,
        outputByteCount: Int
    ) -> [UInt8]? {
        guard iterations > 0, outputByteCount > 0, outputByteCount <= maxOutputByteCount else {
            return nil
        }
        let blockCount = (outputByteCount + blockByteCount - 1) / blockByteCount
        // Reserve whole blocks up front. An append past the reserved capacity
        // would reallocate and free a T-holding buffer unwiped.
        var derived: [UInt8] = []
        derived.reserveCapacity(blockCount * blockByteCount)
        // blockCount <= 2^32 - 1 by the guard above, so the index fits a UInt32.
        for index in 1...UInt32(blockCount) {
            var t = block(password: password, salt: salt, iterations: iterations, index: index)
            derived.append(contentsOf: t)
            secureZero(&t)
        }
        // Exact-length case: `derived` is the caller-owned result and is returned
        // as-is. `Array(derived.prefix(n))` would share its buffer, so wiping
        // `derived` afterwards would copy-on-write and wipe a fresh copy instead.
        if outputByteCount == derived.count {
            return derived
        }
        // Otherwise copy the prefix into a fresh array, then wipe the whole
        // accumulator: its tail past `outputByteCount` is secret too.
        let result = Array(derived.prefix(outputByteCount))
        secureZero(&derived)
        return result
    }

    /// T_i = U_1 xor ... xor U_c, for the 1-based block `index`.
    private static func block(
        password: [UInt8],
        salt: [UInt8],
        iterations: UInt32,
        index: UInt32
    ) -> [UInt8] {
        // S || INT_32_BE(i), built in one exactly-sized buffer.
        var blockInput: [UInt8] = []
        blockInput.reserveCapacity(salt.count + 4)
        blockInput.append(contentsOf: salt)
        blockInput.append(UInt8(truncatingIfNeeded: index >> 24))
        blockInput.append(UInt8(truncatingIfNeeded: index >> 16))
        blockInput.append(UInt8(truncatingIfNeeded: index >> 8))
        blockInput.append(UInt8(truncatingIfNeeded: index))
        var u = GrantHKDF.hmac(key: password, data: blockInput)
        secureZero(&blockInput)
        // T starts as its own zero buffer, never a copy of U, so wiping U can
        // never touch storage T shares.
        var t = [UInt8](repeating: 0, count: blockByteCount)
        xor(&t, u)
        for _ in 1..<iterations {
            // Swap so that `u` holds U_j and `next` holds U_{j-1}, then wipe U_{j-1}.
            var next = GrantHKDF.hmac(key: password, data: u)
            swap(&u, &next)
            secureZero(&next)
            xor(&t, u)
        }
        secureZero(&u)
        return t
    }

    /// accumulator ^= value, byte by byte; both are hLen bytes.
    private static func xor(_ accumulator: inout [UInt8], _ value: [UInt8]) {
        for position in accumulator.indices {
            accumulator[position] ^= value[position]
        }
    }
}
