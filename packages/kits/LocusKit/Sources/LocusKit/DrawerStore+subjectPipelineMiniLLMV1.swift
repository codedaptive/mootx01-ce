// DrawerStore+subjectPipelineMiniLLMV1.swift
//
// `subjectPipelineMiniLLMV1`: Pipeline-version tag for subjects produced by the on-device miniLLM
// rider.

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
    /// Pipeline-version tag for subjects produced by the on-device miniLLM
    /// rider. The provenance tiers stored in
    /// `subject_pipeline_version` (trust ladder, highest first):
    ///   ai-v1            — the filing/backfill AI (capture + setSubject)
    ///   minillm-v1       — the model rider
    ///   consolidation-v1 — the deterministic vague-tier writer
    ///   seed-v1          — structural charter-hint seeds
    ///   import-v1        — batch seed files (moot_json_import, schema v1.1)
    /// A version differing from a requested producer contract marks the
    /// row a REGENERATION candidate (`countMissingSubject`) — the
    /// migration lever.
    public static let subjectPipelineMiniLLMV1 = "minillm-v1"
}
