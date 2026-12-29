import EstateEncryption
import Foundation

private typealias Migrator = EstateEncryptionMigrator

/// Breaches of "the source keeps its bytes and still classifies as plaintext".
public func sourceKeptBreaches(_ source: URL, before: Data) -> [String] {
    var breaches: [String] = []
    if let after = bytes(at: source) {
        if after != before {
            breaches.append("source bytes changed")
        }
    } else {
        breaches.append("source unreadable after the run")
    }
    if Migrator.detectEstateFileState(at: source) != .plaintext {
        breaches.append("source no longer classifies as plaintext")
    }
    return breaches
}
