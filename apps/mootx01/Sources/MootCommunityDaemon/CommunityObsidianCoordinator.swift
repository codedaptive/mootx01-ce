// CommunityObsidianCoordinator.swift
// Daemon-owned lifecycle coordinator for the Obsidian continuous-sync service (CORE-06): stored state and init.
//
// ARCHITECTURE
// ───────────────────────────────────────────────────────────────────────────
// This actor WRAPS VaultResidentService (and its underlying VaultWatcher,
// VaultBridge, ObsidianAdapter, and VaultExportScope) — it does NOT rebuild
// sync mechanics. All vault↔estate movement is delegated to VaultResidentService.
//
// The coordinator owns:
//   1. Two durable sidecar files:
//      - obsidian-authorization.json  — vault URL, displayName, bookmark data,
//                                       validity state (valid | needsRenewal).
//      - obsidian-state.json          — enabled flag, checkpointAt, recordCount,
//                                       and the current interruption/error state.
//   2. Lifecycle of VaultResidentService: start on enable, stop on disable.
//   3. Runtime status projection: maps the current service state onto the
//      contract's ObsidianStatus union honestly.
//   4. A periodic health-check task (default 30 s; injectable for tests)
//      that verifies vault directory accessibility and transitions to
//      interrupted{vault-access-revoked, retryable:true} when it fails.
//
//
// PRIVACY FENCE
// ───────────────────────────────────────────────────────────────────────────
// VaultResidentService always calls VaultBridge.export with scope: .exportable
// (AdjectiveExportability == .public_). Non-exportable drawers (private/restricted/
// secret/default) NEVER reach the vault through this service. The fence is
// enforced inside VaultResidentService and VaultBridge — the coordinator does
// not re-enforce it but the acceptance test verifies it end-to-end.
//
// IDEMPOTENCY
// ───────────────────────────────────────────────────────────────────────────
// VaultBridge.export is idempotent: repeated observation of the same exportable
// drawer produces the same vault note, not duplicates. The VaultBridge uses a
// note's stableSourceKey to derive the vault path; writing the same content to
// the same path is a no-op at the filesystem level and a drawersSkippedUnchanged
// event at the coordinator level.
//
//
// Bookmark handling: CommunityObsidianCoordinator+Authorization.swift. Checkpoint
// durability: CommunityObsidianCoordinator+Interruption.swift. Sidecar shapes:
// CommunityObsidianCoordinator+Sidecars.swift.

import Foundation
import GeniusLocusKit
import LocusKit
import VaultKit

/// Daemon-owned lifecycle coordinator wrapping VaultResidentService.
///
/// Construct one instance per daemon and inject it into `CommunityContractDispatch`.
/// In production the layout URL is `~/Library/Application Support/MOOTx01/`; tests
/// use a per-test temp directory.
///
/// The actor serializes all state access — concurrent tool calls are safe.
public actor CommunityObsidianCoordinator: Sendable {

    // MARK: - Stored properties

    /// The layout directory — parent of sidecars (obsidian-*.json).
    public let layoutURL: URL

    /// The GeniusLocusKit instance for VaultResidentService.
    let kit: GeniusLocusKit

    /// The open estate handle for VaultResidentService.
    let handle: EstateHandle

    /// Poll interval for the VaultWatcher inside VaultResidentService (seconds).
    /// Shorter in tests for faster cycle detection. Default 10 s.
    let watcherPollSeconds: Int

    /// Estate→vault push interval inside VaultResidentService (seconds).
    /// Shorter in tests for faster convergence. Default 60 s.
    let estatePollSeconds: Int

    /// Health-check interval: how often to verify vault directory access (seconds).
    /// Shorter in tests for rapid interrupted-state detection. Default 30 s.
    let healthCheckSeconds: Int

    // MARK: - Derived paths

    var authorizationURL: URL {
        layoutURL.appendingPathComponent("obsidian-authorization.json")
    }
    var stateURL: URL {
        layoutURL.appendingPathComponent("obsidian-state.json")
    }

    // MARK: - Runtime state

    /// The live VaultResidentService (nil when service is not running).
    var service: VaultResidentService?

    /// Background task that periodically checks vault health.
    var healthTask: Task<Void, Never>?

    /// Current in-memory runtime phase. Derived from service state; not persisted.
    /// Initialized to .stopped on every coordinator instance (daemon restart starts
    /// from stopped; the persisted state tells us if we SHOULD be running).
    var runtimePhase: RuntimePhase = .stopped

    // MARK: - Init

    /// Construct a coordinator.
    ///
    /// - Parameters:
    ///   - layoutURL:         Layout directory for sidecar files.
    ///   - kit:               Open GeniusLocusKit instance (for VaultResidentService).
    ///   - handle:            Open EstateHandle (for VaultResidentService).
    ///   - watcherPollSeconds: VaultWatcher poll interval inside VaultResidentService.
    ///   - estatePollSeconds: Estate→vault push interval inside VaultResidentService.
    ///   - healthCheckSeconds: Vault health-check interval.
    public init(
        layoutURL: URL,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        watcherPollSeconds: Int = 10,
        estatePollSeconds: Int = 60,
        healthCheckSeconds: Int = 30
    ) {
        self.layoutURL = layoutURL
        self.kit = kit
        self.handle = handle
        self.watcherPollSeconds = watcherPollSeconds
        self.estatePollSeconds = estatePollSeconds
        self.healthCheckSeconds = healthCheckSeconds
    }
}
