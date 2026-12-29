// SnapshotRegistryFixtures.swift
//
// The HLC pairs and corrupt registry columns SnapshotRegistryTests runs over, and the
// helpers that insert them (`insertCorruptRow` takes any registry column). The suite is in SnapshotRegistryTests.swift.

import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension SnapshotRegistryTests {

    /// Two stamps per pair, the first ordered before the second.
    static let pairs: [(HLC, HLC)] = [
        (HLC(physicalTime: 1_700_000_000_000, logicalCount: 1, nodeID: 2),
         HLC(physicalTime: 1_700_000_000_000, logicalCount: 2, nodeID: 1)),
        // 2^41 ms (about 2039) is the next point where present-day milliseconds wrap the packed form's 40 physical bits, so the packed values order the two stamps backwards.
        (HLC(physicalTime: 2_199_023_255_551, logicalCount: 0, nodeID: 1),
         HLC(physicalTime: 2_199_023_255_552, logicalCount: 0, nodeID: 1)),
    ]

    /// Creates the pair's snapshots, the second stamp ("B") first, then the first ("A").
    func insertPair(_ pair: (HLC, HLC), into store: any RowStore) async throws {
        for (hlc, label) in [(pair.1, "B"), (pair.0, "A")] {
            _ = try await SnapshotRegistryOps.createSnapshot(
                rowStore: store, hlc: hlc, label: label,
                createdAt: Date(timeIntervalSince1970: 1_700_000_000), attestations: [])
        }
    }

    /// One corrupt registry column per row (an HLC, `snapshot_id` or
    /// `created_at` column), the column it names, and its stored text: a
    /// text value verbatim, an integer in decimal, `.null` as "null".
    /// 2_147_483_648 is Int32.max + 1 and -2_147_483_649 is Int32.min - 1.
    static let corruptRegistry: [(column: String, value: TypedValue, storedText: String)] = [
        ("physical_time", .text("x"), "x"),
        ("logical_count", .int(2_147_483_648), "2147483648"),
        ("node_id", .int(-2_147_483_649), "-2147483649"),
        ("snapshot_id", .int(7), "7"),
        ("snapshot_id", .null, "null"),
        ("created_at", .text("not-a-time"), "not-a-time"),
        ("created_at", .null, "null"),
    ]

    func insertCorruptRow(_ column: String, _ value: TypedValue, into store: any RowStore) async throws {
        var values: [String: TypedValue] = [
            "snapshot_id": .text("corrupt"), "hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)),
            "label": .null, "created_at": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)),
            "physical_time": .int(1), "logical_count": .int(0), "node_id": .int(0),
        ]
        values[column] = value
        _ = try await store.insert(table: SnapshotTables.registry, values: values)
    }
}
