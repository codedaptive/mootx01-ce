// CommunityTransferCoordinator.swift
//
// Daemon-owned durable job layer for the nine transfer-family endpoints
// (CORE-07).
//
// ARCHITECTURE
// ───────────────────────────────────────────────────────────────────────────
// This actor COMPOSES onto the existing VaultKit import/export mechanics:
//   • JsonImportBridge  — JSON seed file parsing and estate import
//   • VaultBridge + ExchangeAdapter — estate export as MOOT JSON
//   • ImportPolicy      — write strategy (bulk window)
//   • VaultExportScope  — which drawers are eligible for export
//
// The coordinator owns:
//   1. Durable job sidecar: transfer-jobs.json (atomic write, .tmp-then-rename).
//      Persisted after every state transition so a crashed coordinator restart
//      can resume reporting job states.
//   2. In-memory plan cache: planToken → TransferPlanRecord. Plans are intentionally
//      ephemeral — a plan's planToken carries the estate state fingerprint at
//      plan time; on execute, the fingerprint is recomputed and must match or
//      the plan is reported stale. Plans do NOT survive coordinator restarts
//      (a stale plan is correctly rejected).
//   3. Background job execution: tasks run async after `execute` returns
//      `submitted{jobID}`. The coordinator serializes state updates via actor
//      isolation.
//
// BOOKMARK HANDLING
// ───────────────────────────────────────────────────────────────────────────
// Same decision as CommunityObsidianCoordinator: in the daemon/test context,
// the base64 bookmark data is decoded as UTF-8 and treated as a file:// URL
// string. Production composition roots supply the actual security-scoped
// bookmark data from the OS file picker.
//
// PLAN TOKEN FORMAT
// ───────────────────────────────────────────────────────────────────────────
// planToken = "<uuid>:<fingerprint>"
//   uuid        — UUIDv4, the sidecar lookup key for this plan
//   fingerprint — SHA-256 hex of sorted occupied lineage UUIDs at plan time
//
// On execute: split the token on ":", recompute fingerprint, reject if stale.
//
// EXACT RETRY IDEMPOTENCY
// ───────────────────────────────────────────────────────────────────────────
// The job sidecar stores planToken → jobID. If execute is called twice with
// the same planToken, the second call returns `submitted{same jobID}` without
// starting a new job. The estate is never written twice for the same plan.
//
// ZERO-MUTATION PLANNING
// ───────────────────────────────────────────────────────────────────────────
// importPlan and exportPlan are READ-ONLY. They call kit.recall + tombstoned
// to get the occupied lineage snapshot and count exportable drawers. No
// capture, no write, no estate mutation. The acceptance test verifies estate
// byte-identity before and after a plan call.
//
// CANCELLATION
// ───────────────────────────────────────────────────────────────────────────
// Jobs have a cancellation flag (actor-isolated Bool). If cancel is called
// while the job Task has not yet started writing, the job transitions to
// cancelled{beforeCommit}. The Task checks the flag only before and after the
// bridge call, so if called during writing the write finishes and the job
// transitions to cancelled{afterCommit{counts}}. If called after completion,
// the outcome is alreadyComplete (the job is terminal). A waiting job has no
// Task: cancel answers cancelled{beforeCommit} and the record stays waiting.
//
// SIDECAR FORMAT: transfer-jobs.json, described in PersistedJob.swift.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

// MARK: - CommunityTransferCoordinator

/// Daemon-owned actor that implements the nine transfer-family endpoints.
///
/// Construct one instance per daemon and inject it into `CommunityContractDispatch`.
/// In production the layout URL is `~/Library/Application Support/MOOTx01/`; tests
/// use a per-test temp directory.
///
/// The actor serializes all state access — concurrent tool calls are safe.
public actor CommunityTransferCoordinator: Sendable {

    // MARK: - Stored properties

    /// Parent of the transfer-jobs.json sidecar.
    public let layoutURL: URL

    /// GeniusLocusKit instance for estate reads and writes.
    let kit: GeniusLocusKit

    /// Open estate handle for all estate operations.
    let handle: EstateHandle

    // MARK: - Derived paths

    var jobsURL: URL {
        layoutURL.appendingPathComponent("transfer-jobs.json")
    }

    // MARK: - In-memory state

    /// Durable job records — keyed by jobID (UUID string). Loaded on init,
    /// written atomically after each state transition.
    var jobs: [String: PersistedJob]

    /// In-memory plan cache — keyed by the UUID portion of planToken.
    /// Intentionally ephemeral: does NOT survive coordinator restarts.
    var plans: [String: TransferPlanRecord]

    /// Cancellation flags per jobID. Checked by executing Tasks before and after
    /// the bridge call. Set by jobCancel() when the job is queued, running or waiting.
    var cancelFlags: [String: Bool]

    // MARK: - Init

    /// Construct a transfer coordinator.
    ///
    /// - Parameters:
    ///   - layoutURL: Layout directory for transfer-jobs.json sidecar.
    ///   - kit:       Open GeniusLocusKit instance.
    ///   - handle:    Open EstateHandle for the estate being transferred to/from.
    public init(layoutURL: URL, kit: GeniusLocusKit, handle: EstateHandle) {
        self.layoutURL = layoutURL
        self.kit = kit
        self.handle = handle
        self.plans = [:]
        self.cancelFlags = [:]
        // Load persisted jobs from sidecar; start fresh if missing or corrupt.
        self.jobs = Self.loadJobs(at: layoutURL)
    }
}
