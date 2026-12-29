// DrawerStore+subjectPipelineAIV1.swift
//
// `subjectPipelineAIV1`: Pipeline-version tag for subjects authored by a calling AI at the
// capture/mutate boundary (as opposed to the miniLLM producer, `minillm-v1`).

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Pipeline-version tag for subjects authored by a calling AI at the
    /// capture/mutate boundary (as opposed to the miniLLM producer,
    /// `minillm-v1`). Stored in `subject_pipeline_version` as provenance
    /// and as the regeneration lever (SPEC B-19).
    public static let subjectPipelineAIV1 = "ai-v1"
}
