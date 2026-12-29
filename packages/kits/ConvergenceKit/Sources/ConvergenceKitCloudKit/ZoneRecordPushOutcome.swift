// ZoneRecordPushOutcome.swift
//
// The per-record outcome reported in a ZonePushProof.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

// MARK: - ZoneRecordPushOutcome

/// The outcome of pushing a single record to CloudKit.
public enum ZoneRecordPushOutcome: Sendable {
    /// The record was accepted by the server. `hlc` is decoded from the CKRecord
    /// the protocol returned in `saveResults` under representation-aware decode.
    case saved(hlc: HLC)

    /// The record ID was successfully deleted from the server.
    case deleted

    /// The record failed to push. `error` is the per-record error from
    /// `saveResults` or `deleteResults`. The batch is partially failed.
    case failed(error: any Error)
}
