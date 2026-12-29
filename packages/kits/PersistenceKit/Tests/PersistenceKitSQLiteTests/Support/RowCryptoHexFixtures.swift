// RowCryptoHexFixtures.swift
// RowCryptoTests setup: decoding the KAT's hex strings to Data.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite

// MARK: - Data hex helpers (test utilities only)

extension Data {
    /// Decode a lowercase hex string to Data. Returns nil for invalid input.
    init?(hexString: String) {
        let hex = hexString.replacingOccurrences(of: " ", with: "")
        guard hex.count % 2 == 0 else { return nil }
        var data = Data(capacity: hex.count / 2)
        var index = hex.startIndex
        while index < hex.endIndex {
            let next = hex.index(index, offsetBy: 2)
            guard let byte = UInt8(hex[index..<next], radix: 16) else { return nil }
            data.append(byte)
            index = next
        }
        self = data
    }
}
