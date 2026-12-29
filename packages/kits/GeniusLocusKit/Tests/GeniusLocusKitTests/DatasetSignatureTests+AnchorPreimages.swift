// DatasetSignatureTests+AnchorPreimages.swift
// DatasetSignatureTests: anchor preimage bytes and cross-leg SHA-256 anchors (suite declared in DatasetSignatureTests.swift).

import Testing
import Foundation
import SubstrateKernel
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension DatasetSignatureTests {
    // MARK: - Anchor preimage tests

    /// Verify the table signature preimage byte layout for the cross-leg anchor fixture.
    ///
    /// Fixture: columns=[{name:"n", dataType:"INTEGER"}], sampledRows=[].
    ///
    /// Expected preimage bytes (25 total):
    ///   0x10                                 1 byte  — domain tag (table)
    ///   0x00 0x00 0x00 0x01                  4 bytes — column count = 1
    ///   0x00 0x00 0x00 0x01                  4 bytes — "n" UTF-8 length = 1
    ///   0x6E                                 1 byte  — "n"
    ///   0x00 0x00 0x00 0x07                  4 bytes — "INTEGER" length = 7
    ///   0x49 0x4E 0x54 0x45 0x47 0x45 0x52  7 bytes — "INTEGER"
    ///   0x00 0x00 0x00 0x00                  4 bytes — sample_row_count = 0
    @Test("anchor table preimage: byte layout matches documented specification")
    func anchorTablePreimageBytes() {
        let cols: [DatasetColumnSummary] = [
            DatasetColumnSummary(name: "n", dataType: "INTEGER"),
        ]
        let preimage = DatasetSignatureComputer.tableSignaturePreimage(
            columns: cols, sampledRows: []
        )
        let expected: [UInt8] = [
            0x10,                                          // domain tag
            0x00, 0x00, 0x00, 0x01,                        // column count = 1
            0x00, 0x00, 0x00, 0x01,                        // "n" length = 1
            0x6E,                                          // 'n'
            0x00, 0x00, 0x00, 0x07,                        // "INTEGER" length = 7
            0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,     // "INTEGER"
            0x00, 0x00, 0x00, 0x00,                        // sample_row_count = 0
        ]
        #expect(preimage == expected,
                "table anchor preimage must match the 25-byte documented layout")
    }

    /// Verify the column signature preimage byte layout for the cross-leg anchor fixture.
    ///
    /// Fixture: name="n", dataType="INTEGER", stats=all-zero, topKValues=[].
    ///
    /// Expected preimage bytes (47 total):
    ///   0x11                                 1 byte  — domain tag (column)
    ///   0x00 0x00 0x00 0x01                  4 bytes — "n" length = 1
    ///   0x6E                                 1 byte  — "n"
    ///   0x00 0x00 0x00 0x07                  4 bytes — "INTEGER" length = 7
    ///   0x49 0x4E 0x54 0x45 0x47 0x45 0x52  7 bytes — "INTEGER"
    ///   0x00 × 8                             8 bytes — count = 0
    ///   0x00 × 8                             8 bytes — distinctCount = 0
    ///   0x00 × 8                             8 bytes — nullCount = 0
    ///   0x00                                 1 byte  — min = null tag (0x00)
    ///   0x00                                 1 byte  — max = null tag (0x00)
    ///   0x00 0x00 0x00 0x00                  4 bytes — top_k_actual = 0
    @Test("anchor column preimage: byte layout matches documented specification")
    func anchorColumnPreimageBytes() {
        let stats = ColumnStats(
            count: 0, distinctCount: 0, nullCount: 0, min: .null, max: .null
        )
        let preimage = DatasetSignatureComputer.columnSignaturePreimage(
            name: "n", dataType: "INTEGER", stats: stats, topKValues: []
        )
        let expected: [UInt8] = [
            0x11,                                              // domain tag
            0x00, 0x00, 0x00, 0x01,                            // "n" length = 1
            0x6E,                                              // 'n'
            0x00, 0x00, 0x00, 0x07,                            // "INTEGER" length = 7
            0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,         // "INTEGER"
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,   // count = 0
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,   // distinctCount = 0
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,   // nullCount = 0
            0x00,                                              // min = null
            0x00,                                              // max = null
            0x00, 0x00, 0x00, 0x00,                            // top_k_actual = 0
        ]
        #expect(preimage == expected,
                "column anchor preimage must match the 47-byte documented layout")
    }

    // MARK: - Cross-leg anchor: SHA-256 of fixed preimage

    /// Assert the SHA-256 of the table anchor preimage equals the hardcoded
    /// expected hex. The Rust counterpart in `dataset_signatures/dataset_signatures_tests.rs` asserts
    /// the SAME hex string from the same preimage bytes.
    ///
    /// If this test fails after a preimage change, both legs must be updated
    /// together and the commit message must document the change.
    @Test("cross-leg anchor: table preimage SHA-256 matches expected hex")
    func crossLegAnchorTableHash() {
        // 25-byte anchor preimage (see anchorTablePreimageBytes for the layout).
        let preimage: [UInt8] = [
            0x10,
            0x00, 0x00, 0x00, 0x01,
            0x00, 0x00, 0x00, 0x01,
            0x6E,
            0x00, 0x00, 0x00, 0x07,
            0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,
            0x00, 0x00, 0x00, 0x00,
        ]
        let digest = SHA256.hash(preimage)
        let hex = digest.map { String(format: "%02x", $0) }.joined()
        #expect(hex == DatasetSignatureAnchors.tableHex,
                "SHA-256 of table anchor preimage must equal the locked cross-leg hex")
    }

    /// Assert the SHA-256 of the column anchor preimage equals the hardcoded
    /// expected hex. The Rust counterpart asserts the same hex.
    @Test("cross-leg anchor: column preimage SHA-256 matches expected hex")
    func crossLegAnchorColumnHash() {
        // 47-byte anchor preimage (see anchorColumnPreimageBytes for the layout).
        let preimage: [UInt8] = [
            0x11,
            0x00, 0x00, 0x00, 0x01,
            0x6E,
            0x00, 0x00, 0x00, 0x07,
            0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00,
            0x00,
            0x00, 0x00, 0x00, 0x00,
        ]
        let digest = SHA256.hash(preimage)
        let hex = digest.map { String(format: "%02x", $0) }.joined()
        #expect(hex == DatasetSignatureAnchors.columnHex,
                "SHA-256 of column anchor preimage must equal the locked cross-leg hex")
    }
}
