// Data+SecretSyncLowercaseHex.swift
//
// Lowercase hex rendering used for SecretSync CloudKit record names.

import Foundation

extension Data {
    var secretSyncLowercaseHex: String {
        map { String(format: "%02x", $0) }.joined()
    }
}
