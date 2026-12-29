import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

/// A prepared batch owns immutable inputs and kit handles, not the GLK actor.
public struct FactExtractionBatchWork: Sendable {
    let estateID: String
    let coordination: PreferredWorkerContext?
    let upgrades: [String: ProviderUpgradeTicket]
    let upgradeContexts: [String: PreferredWorkerContext]
    let revalidateUpgrade: @Sendable (ProviderUpgradeTicket) async throws -> PreferredWorkerContext?
    let executionRequest: LocalExecutionRequest
    let localExecutionInput: LocalExecutionInputProvider?
    let localMode: DeviceExecutionMode
    /// Test seam: runs with the source ID just before the refusal reset's
    /// conditional checkpoint write, so a test can move the checkpoint first
    /// and make that write lose its race. Nil in the product.
    var beforeRefusalReset: (@Sendable (String) async throws -> Void)? = nil

    func resourceEligibility() async -> LocalExecutionReport {
        LocalExecutionAdmission.evaluate(await localExecutionInput?(), request: executionRequest, mode: localMode)
    }
    let derivations: DerivationStore
    let drawers: [Drawer]
    let extractor: any FactExtractor
    let recipeID: String
    let qualifier: (any FactQualifier)?
    let qualificationPolicy: FactQualificationPolicy?
    let languageHint: String?
    let qualificationStorage: any Storage
    let checkpoints: QueueCheckpointStore
    let store: DrawerStore
    let now: Date
    let traversedForward: Bool
    let lease: QueueCheckpointLease
    /// Per-source in-flight fence (DutyLimits.factSourceLeaseSeconds).
    let sourceLeaseSeconds: Int
    /// The estate's fact confidence floor, read when the batch was prepared
    /// (contract 2.0.0 C17). A candidate below it is dropped before staging
    /// and counted as a rejected candidate (`<template>:below_floor`).
    let confidenceFloor: Double

    /// The local checkpoint stream of staged results whose discard failed
    /// (`FactDerivationAdapter.publishingAgainstGuardedRow`). Never synced.
    static let undiscardedStream = StreamID(rawValue: "fact-extraction-undiscarded")
    /// Checkpoint IDs are unique across streams, so the record carries its
    /// own prefix.
    static func undiscardedJobID(_ resultID: String) -> JobID { JobID(rawValue: "fact-undiscarded:" + resultID) }
}
