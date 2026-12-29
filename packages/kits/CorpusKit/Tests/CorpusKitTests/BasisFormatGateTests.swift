// BasisFormatGateTests.swift
//
// The framing rule behind the open-path format-version gate:
// `BasisBlobFrame.isStaleVersion` reports a persisted blob as stale only when
// it carries the current provider magic under another format-version byte.
// The SQLite open/reindex path that uses the rule is tested in the
// integration target's BasisFormatGateSQLiteTests.swift.

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders

@Suite("BasisFormatGate")
struct BasisFormatGateTests {

    @Test("BasisBlobFrame.isStaleVersion fires on the same magic under another version only")
    func frameStalenessRule() {
        let current = Data("RIB1".utf8) + Data([basisFormatVersion])
        let stale = Data("RIB1".utf8) + Data([basisFormatVersion &- 1]) + Data([0, 1, 2])
        #expect(BasisBlobFrame.isStaleVersion(persisted: stale, current: current))
        #expect(!BasisBlobFrame.isStaleVersion(persisted: current, current: current))
        // A keying error (other magic) is corruption for the decoder, not skew.
        #expect(!BasisBlobFrame.isStaleVersion(persisted: Data("PPB1".utf8) + Data([1]), current: current))
        // Too short to frame: never stale (the decoder reports the truncation).
        #expect(!BasisBlobFrame.isStaleVersion(persisted: Data("RIB".utf8), current: current))
        #expect(BasisBlobFrame.formatVersion(of: current) == basisFormatVersion)
        #expect(BasisBlobFrame.formatVersion(of: Data([1, 2])) == nil)
    }
}
