
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

extension GeniusLocusKit {
    /// One bounded consolidation sweep (§3.1 + §3.2 + §5.1). Returns the
    /// count of consolidation acts (new vague items + fold-ins).
    ///
    /// Invoked from DreamingDaemon maintenance windows only (D9) — never
    /// from any capture path. Idempotent across re-runs: consolidated
    /// constituents carry `representedByVague` and drop out of the pool.
    @discardableResult
    public func consolidationSweep(
        handle: EstateHandle,
        distillFn: @escaping @Sendable (DistillationInput) -> DistillationOutput,
        now: Date,
        config: ConsolidationConfig = ConsolidationConfig(),
        limit: Int? = nil
    ) async throws -> Int {
        try await consolidationSweepReport(
            handle: handle, distillFn: distillFn, now: now,
            config: config, limit: limit
        ).totalActs
    }
}
