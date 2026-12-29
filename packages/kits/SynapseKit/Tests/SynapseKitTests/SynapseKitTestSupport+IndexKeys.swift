// SynapseKitTestSupport+IndexKeys.swift
//
// The record-key fixture shared by the binary index suites (the MIHIndex suites,
// BruteForceIndexTests and ResidentArrayStoreTests).

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

/// Build a VectorRecordKey with itemID and default model.
func key(_ itemID: String,
                 modelID: String = "model-a",
                 modelVersion: String = "1") -> VectorRecordKey {
    VectorRecordKey(itemID: itemID, vectorIndex: 0,
                    modelID: modelID, modelVersion: modelVersion)
}
