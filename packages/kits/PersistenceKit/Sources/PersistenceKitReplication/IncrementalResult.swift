// IncrementalResult.swift
//
// Internal result type for the incremental sync transaction.

import Foundation
import PersistenceKit
import SubstrateTypes

/// Internal result from the incremental sync transaction.
struct IncrementalResult: Sendable {
    let rowsWritten: Int
    let deletesWritten: Int
    let auditEventsWritten: Int
    let blobOpsWritten: Int
    let hlcWatermark: HLC?
}
