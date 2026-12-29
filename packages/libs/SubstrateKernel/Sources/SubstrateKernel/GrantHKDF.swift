// GrantHKDF.swift
//
// RFC 5869 HKDF-SHA256, built entirely over the in-repo SHA256 primitive.
//
// Purpose: the grant scope-key derivation surface (ScopeKeyVault) requires
// HKDF-SHA256 to bind a scope key to the estate's Ed25519 identity and the
// grant id. HKDF is implemented here, over the in-repo SHA256, instead of
// using CryptoKit's `HKDF<SHA256>`, so the derivation has no platform crypto
// dependency. Output is checked against RFC 5869 Appendix A.1, A.2 and A.3 in
// HKDFTests.
//
// The two-step RFC 5869 construction:
//
//   extract(salt, ikm) → prk
//     HMAC-SHA256(key=salt, data=ikm)
//
//   expand(prk, info, length) → okm
//     T(1) = HMAC-SHA256(key=prk, data=info || 0x01)
//     T(n) = HMAC-SHA256(key=prk, data=T(n-1) || info || n)
//     okm  = T(1) || T(2) || ... truncated to `length` bytes
//
// HMAC-SHA256 is the RFC 2104 construction:
//   HMAC(key, data) = SHA256((key xor opad) || SHA256((key xor ipad) || data))
//   where ipad = 0x36 repeated 64× and opad = 0x5C repeated 64×.
//   Keys longer than 64 bytes are SHA-256-hashed to 32 bytes first.

import Foundation

/// RFC 5869 HKDF-SHA256. Pure, dependency-free, deterministic.
///
/// Uses the in-repo `SHA256` (FIPS 180-4) for both the HMAC inner and outer
/// hashes. No CryptoKit dependency.
public enum GrantHKDF {

    // MARK: - RFC 5869 internals

    /// RFC 5869 §2.2 Extract step.
    /// `prk = HMAC-SHA256(key=salt, data=ikm)`
    static func extract(salt: [UInt8], ikm: [UInt8]) -> [UInt8] {
        hmac(key: salt, data: ikm)
    }

    /// RFC 5869 §2.3 Expand step.
    /// Generates `length` bytes by chaining HMAC invocations, each appending
    /// the counter byte. `length` must be ≤ 32 × 255.
    ///
    /// `prk` is borrowed, so this function does not wipe it; the caller that owns
    /// the PRK wipes it. The returned array is caller-owned.
    static func expand(prk: [UInt8], info: [UInt8], length: Int) -> [UInt8] {
        precondition(length <= 32 * 255, "HKDF-SHA256 can produce at most 8160 bytes")
        // Reserve whole 32-byte blocks up front. An append past the reserved
        // capacity would reallocate and free a T(n)-holding buffer unwiped.
        let blockCount = (length + 31) / 32
        var okm: [UInt8] = []
        okm.reserveCapacity(blockCount * 32)
        var t: [UInt8] = []
        var counter: UInt8 = 1
        while okm.count < length {
            // data = T(n-1) || info || counter, built in one buffer so that no
            // intermediate concatenation temporary holds secret bytes.
            var data: [UInt8] = []
            data.reserveCapacity(t.count + info.count + 1)
            data.append(contentsOf: t)
            data.append(contentsOf: info)
            data.append(counter)
            var next = hmac(key: prk, data: data)
            secureZero(&data)
            // Swap so that `t` holds T(n) and `next` holds T(n-1), then wipe T(n-1).
            swap(&t, &next)
            secureZero(&next)
            okm.append(contentsOf: t)
            counter &+= 1
        }
        secureZero(&t)
        // Exact-length case (length is a whole number of 32-byte blocks): `okm`
        // already holds exactly the requested bytes and is the caller-owned result,
        // so it is returned as-is and not wiped. Over the full range,
        // `Array(okm.prefix(length))` shares okm's buffer, so a `secureZero(&okm)`
        // afterwards would copy-on-write and wipe a fresh copy, not the buffer the
        // caller receives.
        if length == okm.count {
            return okm
        }
        // Otherwise copy the requested prefix into a fresh array, then wipe the whole
        // accumulator. Its tail past `length` is unused bytes of the last block and
        // is secret too.
        let result = Array(okm.prefix(length))
        secureZero(&okm)
        return result
    }
}
