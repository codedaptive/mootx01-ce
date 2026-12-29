// ciphertextBytes.swift
//
// Shared by the R-78 create and directory-scan tests.

import Foundation

/// Bytes the classifier reads as ciphertext: 4096 bytes without the SQLite magic.
public func ciphertextBytes() -> Data {
    Data(repeating: 0xA5, count: 4096)
}
