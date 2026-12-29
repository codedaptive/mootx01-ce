import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes

/// The GeniusLocusKit read verbs the recipes call (S-325). Package access, so
/// the test support target in this package conforms its in-memory fake that
/// drives the recipes; production passes the GeniusLocusKit actor.
package protocol RecipeEstateReads: Sendable {
    /// Recall the drawers selected by a frame, at the caller's instant.
    func recall(_ handle: EstateHandle, _ frame: RecallFrame, now: Date) async throws -> [Drawer]
    /// Read a wing's tunnels with the requested sensitivity inclusion.
    func recallTunnels(_ handle: EstateHandle, wing: String, includingRestricted: Bool) async throws -> [Tunnel]
    /// Resolve parent-node IDs to wing and room display names.
    func resolveNodeNames(_ handle: EstateHandle, parentNodeIds: [String]) async throws -> [String: (wing: String, room: String)]
    /// Mine multi-antecedent rules from the estate's audit log.
    func mineAprioriRules(estate: EstateHandle, thresholds: AprioriThresholds) async throws -> [AprioriRule]
    func glkFingerprintsCaptured(in handle: EstateHandle, window: ClosedRange<Date>, now: Date) async throws -> [Fingerprint256]
    func glkFingerprintBitSeries(in handle: EstateHandle, bit: Int, bucketSeconds: Int, bucketCount: Int, endingAt: Date, now: Date) async throws -> [Bool]
    /// Read temporal audit entries within the window and allowed row set.
    func glkEventLagPairs(in handle: EstateHandle, window: ClosedRange<Date>, lagBuckets: [Int], allowedRowIDs: Set<String>?) async throws -> [TemporalAuditEntry]
    /// Read drawer IDs whose event times fall within the window.
    func glkDrawerIDsForEventTimeWindow(in handle: EstateHandle, window: ClosedRange<Date>) async throws -> Set<String>
    /// Read drawers at the requested hydration level and limit.
    func allDrawers(in handle: EstateHandle, hydrationLevel: HydrationLevel, limit: Int?) async throws -> [Drawer]
    /// Read the calibration curve for a model, when one exists.
    func glkCalibrationCurve(for handle: EstateHandle, modelID: String) async throws -> MatrixCalibrationCurve?
    /// Execute a scored recall request at the caller's instant.
    func recall(_ handle: EstateHandle, _ request: GLKRecallRequest, now: Date) async throws -> GLKRecallResult
    /// Query a provisioned signal using the supplied request.
    func querySignal(_ handle: EstateHandle, _ request: SignalReadRequest) async throws -> SignalReadResult
    /// Read similar memories subject to the supplied filter.
    func similarRecall(_ handle: EstateHandle, query: String, limit: Int, filter: LocusKit.Filter) async throws -> [RecallHit]
    /// Read active tunnels of the requested kinds touching the drawer IDs.
    func activeTunnels(in handle: EstateHandle, kinds: Set<TunnelKind>, touching drawerIds: [String], direction: TunnelReadDirection) async throws -> [Tunnel]
    /// Read facts nearest to a vector or text probe.
    func factsNearest(_ handle: EstateHandle, probe: FactProbe, limit: Int) async throws -> [FactVectorMatch]
    /// Read facts matching the text query.
    func factsMatchingText(_ handle: EstateHandle, text: String, limit: Int) async throws -> [FactLexicalMatch]
    /// Read supporting memories for each addressed fact, at the caller's instant.
    func memoriesForFacts(_ handle: EstateHandle, factIDs: [String], limit: Int, now: Date) async throws -> [String: [FactMemoryMatch]]
    /// Read the estate's provisioned recall tuning, `.default` when none is stored.
    func provisionedRecallTuning(for handle: EstateHandle) async throws -> RecallTuningManifest
    /// Read the bodies of the addressed drawers, keyed by drawer ID.
    func hydrate(_ handle: EstateHandle, ids: [String]) async throws -> [String: String]
    /// Read the addressed drawers that pass the frame's filters, at the requested hydration level.
    func hydrate(_ handle: EstateHandle, ids: [String], matchingFrame frame: RecallFrame, hydrationLevel: HydrationLevel) async throws -> [Drawer]
    /// Read every association recorded in the estate.
    func recallAssociations(_ handle: EstateHandle) async throws -> [LocusKit.Association]
    /// Resolve a branch ID to the live branch this kit derived, nil when it holds none.
    func branchHandle(for branchID: BranchID) async -> (any BranchHandle)?
}
