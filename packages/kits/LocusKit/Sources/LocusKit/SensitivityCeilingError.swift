import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

/// Thrown by SensitivityFilteredRowStore when an inbound sync write carries a row
/// whose adjectiveBitmap sensitivity tier exceeds the configured syncCeiling.
///
/// PullCycle catches this per-record and increments its conflict counter, then
/// continues to the next record. The above-ceiling row is not written locally.
/// The record is not applied locally, and the conflict count reflects the gate
/// rejection.
public struct SensitivityCeilingError: Error, Sendable, CustomStringConvertible {
    public let table: String
    public let sensitivityRaw: Int
    public let ceilingRaw: Int

    public var description: String {
        "CVK sensitivity ceiling violation: table='\(table)' row sensitivity raw \(sensitivityRaw) > ceiling raw \(ceilingRaw)"
    }
}
