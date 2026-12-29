#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentTrainingCapacity.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

/// Conservative five-signal training-capacity contract. The calibrated
/// 320 KiB/content slope exceeds the measured 26.9 GiB / 98,118-Drawer
/// peak; the 2 GiB floor covers runtime and fixed provider workspaces. By
/// default migration may consume at most 80% of physical RAM. Operators may
/// provide a lower cgroup/job budget with MOOT_MIGRATION_MEMORY_BUDGET_BYTES.
public enum SharedContentTrainingCapacity {
    public static let fixedBytes: UInt64 = 2 * 1_024 * 1_024 * 1_024
    public static let bytesPerContent: UInt64 = 320 * 1_024

    public static func requiredBytes(contentCount: Int) -> UInt64 {
        fixedBytes + UInt64(max(0, contentCount)) * bytesPerContent
    }

    public static func budgetBytes(environment: [String: String] = ProcessInfo.processInfo.environment) -> UInt64 {
        if let raw = environment["MOOT_MIGRATION_MEMORY_BUDGET_BYTES"],
           let explicit = UInt64(raw), explicit > 0 {
            return explicit
        }
        return ProcessInfo.processInfo.physicalMemory * 4 / 5
    }

    public static func require(contentCount: Int) throws {
        try require(contentCount: contentCount, budgetBytes: budgetBytes())
    }

    public static func require(contentCount: Int, budgetBytes: UInt64) throws {
        let required = requiredBytes(contentCount: contentCount)
        guard required <= budgetBytes else {
            throw SharedContentMigrationError.insufficientTrainingCapacity(
                contentCount: contentCount, requiredBytes: required, budgetBytes: budgetBytes)
        }
    }
}
#endif
