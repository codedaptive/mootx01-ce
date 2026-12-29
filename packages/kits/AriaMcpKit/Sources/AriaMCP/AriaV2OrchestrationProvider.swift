// AriaV2OrchestrationProvider.swift — the typed orchestration engine boundary.

import AriaMCPWire
import Foundation

/// Typed direct-engine boundary. Production adapters bind these methods to
/// GroundedSynthesis, MigrationBenchmark, and GeniusLocusKit federated recall;
/// no method accepts or returns a legacy transport payload.
public protocol AriaV2OrchestrationProvider: Sendable {
    func synthesize(_ request: AriaV2SynthesizeRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2SynthesisData
    func runMigration(_ request: AriaV2RunMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationData
    func confirmMigration(_ request: AriaV2ConfirmMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationConfirmationData
    func federatedSearch(_ request: AriaV2FederatedSearchRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2FederatedSearchData
}
