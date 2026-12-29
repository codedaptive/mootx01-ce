// Data+HexEncoded.swift — ConvergenceKitFederation
//
// Data's hex-string initializer, used to decode the Ed25519 key from a certificate's SubjectAltName.

import Foundation

// MARK: - Data hex decode helper

extension Data {
    /// Initialize from a lowercase hex string. Returns nil if the string is not valid hex
    /// or has an odd number of characters.
    init?(hexEncoded: String) {
        guard hexEncoded.count % 2 == 0 else { return nil }
        var bytes: [UInt8] = []
        bytes.reserveCapacity(hexEncoded.count / 2)
        var index = hexEncoded.startIndex
        while index < hexEncoded.endIndex {
            let next = hexEncoded.index(index, offsetBy: 2)
            guard let byte = UInt8(hexEncoded[index ..< next], radix: 16) else { return nil }
            bytes.append(byte)
            index = next
        }
        self.init(bytes)
    }
}
