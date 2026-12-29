// GrantHKDF+HMAC.swift: RFC 2104 HMAC-SHA256.

extension GrantHKDF {
    // MARK: - RFC 2104 HMAC-SHA256

    /// HMAC-SHA256(key, data) per RFC 2104. Uses the in-repo `SHA256`.
    ///
    /// Public so SubstrateLib's KeyedCommitment API can compute HMAC-SHA256
    /// over canonical leaf payload bytes without reimplementing the
    /// construction.
    ///
    /// Wiping: the key block, the pads, the inner input and the inner digest are
    /// wiped before return, and so is the hashed copy of a long key. `key` and
    /// `data` are borrowed and not wiped. The returned MAC is caller-owned.
    public static func hmac(key: [UInt8], data: [UInt8]) -> [UInt8] {
        // SHA-256 block size is 64 bytes.
        let blockSize = 64

        // Normalise the key to exactly blockSize bytes. A key longer than the
        // block is pre-hashed to 32 bytes (RFC 2104 §2); that hashed copy is a
        // secret derived from the key, so it is wiped once copied into the block.
        var k = [UInt8](repeating: 0, count: blockSize)
        if key.count > blockSize {
            var hashedKey = SHA256.hash(key)
            k.replaceSubrange(0..<hashedKey.count, with: hashedKey)
            secureZero(&hashedKey)
        } else {
            k.replaceSubrange(0..<key.count, with: key)
        }

        // ipad = 0x36 × 64, opad = 0x5C × 64. The key block is not needed once
        // both pads are derived, so it is wiped here.
        var ipad: [UInt8] = k.map { $0 ^ 0x36 }
        var opad: [UInt8] = k.map { $0 ^ 0x5C }
        secureZero(&k)

        // inner = SHA256(ipad || data), built in one buffer. Wiped after hashing,
        // together with the pad it was built from, once it is no longer needed.
        var innerInput: [UInt8] = []
        innerInput.reserveCapacity(blockSize + data.count)
        innerInput.append(contentsOf: ipad)
        innerInput.append(contentsOf: data)
        var inner = SHA256.hash(innerInput)
        secureZero(&innerInput)
        secureZero(&ipad)

        // mac = SHA256(opad || inner)
        var outerInput: [UInt8] = []
        outerInput.reserveCapacity(blockSize + inner.count)
        outerInput.append(contentsOf: opad)
        outerInput.append(contentsOf: inner)
        let mac = SHA256.hash(outerInput)
        secureZero(&outerInput)
        secureZero(&opad)
        secureZero(&inner)
        return mac
    }
}
