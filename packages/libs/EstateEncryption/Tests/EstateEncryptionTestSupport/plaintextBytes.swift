// plaintextBytes.swift
//
// Shared by the R-78 create and directory-scan tests.

import Foundation

/// Bytes the classifier reads as plaintext: the 16-byte SQLite magic, padded to 4096.
public func plaintextBytes() -> Data {
    var bytes = Data("SQLite format 3".utf8) + Data([0x00])
    let padding = 4096 - bytes.count
    bytes.append(Data(repeating: 0, count: padding))
    return bytes
}
