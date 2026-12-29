import Foundation

// MARK: - TransferPort  (Community Import/Export Workflow)
//
// Feature-local presentation port. Lossless projection of CONTRACT-06 and
// CONTRACT-08.
//
// CONTRACT-06 plan phase: recognized format, candidate counts, conflicts,
// policy exclusions, invalid items, estimated effects, execution permission.
// CONTRACT-06 execution phase: stable job identity, progress, cancellation,
// completion counts, terminal receipt or failure.
// Job vocabulary: queued, running, waiting, completed, failed, cancelled.
// CONTRACT-08: stable identities across refresh/reconnect; bounded typed
// error codes; no raw contents or secrets across the port.
//
// PLAN-BEFORE-MUTATION rule (verbatim from Community 1.1 requirements):
// Execution is structurally unreachable without a daemon plan carrying
// executionPermitted == true. The model must never call executeImport or
// executeExport unless it holds such a plan. Mutation-sensitive test:
// a fake that refuses the plan must yield zero execute-port calls.
//
// FAIL-CLOSED rule (verbatim):
// "When required authority, policy, data, daemon availability, compatibility,
//  or recovery state cannot be proven, the operation does not proceed and does
//  not fall back to a less protected path."
//
// Nothing in this file reaches MootGateway, SQLite, PersistenceKit, LocusKit,
// GeniusLocusKit, or any estate store. All business rules and state transitions
// are daemon-owned. Models render typed daemon state and submit typed requests;
// they never recompute daemon outcomes.
//
// The production adapter is DaemonTransferPort. TransferModel tests run
// against a fake daemon conformer in CommunityBoundaryTests/Transfer/.

/// Feature-local presentation port for community import/export.
/// Lossless projection of CONTRACT-06 and CONTRACT-08.
///
/// The production conformer is DaemonTransferPort.
/// Models receive a conformer through injection — no global/singleton writer.
///
/// FAIL-CLOSED: when daemon state cannot be proven, the operation does not
/// proceed and does not fall back to a less-protected path. The port
/// communicates failure through typed outcomes, never through silent no-ops.
///
/// PLAN-BEFORE-MUTATION: execution methods (`executeImport`, `executeExport`)
/// are only called by the model when it holds a daemon plan with
/// `executionPermitted == true`. The model enforces this structurally
/// (mutation-sensitive: zero execute calls when plan refuses permission).
public protocol TransferPort: Sendable {

    // MARK: Import flow

    /// Present a source picker and return the daemon's evaluation of the
    /// selected source, including format recognition.
    ///
    /// Requirement 1: source selection is the first import step. A cancelled
    /// or denied outcome must not trigger a plan call.
    func selectImportSource() async -> ImportSourceOutcome

    /// Ask the daemon to plan the import from the given source URL.
    ///
    /// The plan carries `executionPermitted` — the structural execution gate.
    /// An unrecognized format must yield a plan with executionPermitted == false.
    func planImport(sourceURL: URL) async -> ImportPlanOutcome

    /// Submit an import job to the daemon.
    ///
    /// PLAN-BEFORE-MUTATION: the model only calls this when it holds a plan
    /// with executionPermitted == true. `planToken` proves plan provenance.
    func executeImport(planToken: String) async -> ImportExecutionOutcome

    // MARK: Export flow

    /// Present a destination picker and return the daemon's acceptance.
    ///
    /// Requirement 2: destination selection precedes scope, plan, and execution.
    /// No data leaves the estate until execution is daemon-accepted.
    func selectExportDestination() async -> ExportDestinationOutcome

    /// Present a scope picker and return the daemon's scope token plus counts.
    ///
    /// Requirement 2: scope selection precedes plan and execution. The daemon
    /// issues a `scopeToken` the model passes to `planExport`.
    func selectExportScope() async -> ExportScopeOutcome

    /// Ask the daemon to plan the export.
    ///
    /// Requirement 4 (policy-ineligible discipline): conformers must ensure
    /// `plan.policyExclusionCount` is never added to `plan.estimatedTransferCount`.
    /// Policy-ineligible content is excluded, not transferred.
    func planExport(destinationURL: URL, scopeToken: String) async -> ExportPlanOutcome

    /// Submit an export job to the daemon.
    ///
    /// PLAN-BEFORE-MUTATION: only callable by the model when it holds a plan
    /// with executionPermitted == true. No data leaves the estate otherwise.
    func executeExport(planToken: String) async -> ExportExecutionOutcome

    // MARK: Shared job management (CONTRACT-08 stable identities)

    /// Load the current state of a job by its stable ID.
    ///
    /// Requirement 5: job state is recoverable after navigation or reconnect
    /// using the same daemon-issued stable job ID. CONTRACT-08: the returned
    /// `jobID` in the status matches the queried ID when found.
    func loadJobStatus(jobID: TransferJobID) async -> TransferJobStatusOutcome

    /// Request the daemon to cancel a running or queued job.
    ///
    /// Requirement 6: the outcome carries the daemon's stage report verbatim.
    /// The model must surface the stage without collapsing distinct cases.
    func cancelJob(jobID: TransferJobID) async -> CancelJobOutcome
}
