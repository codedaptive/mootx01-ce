// CommunityEstateLifecycleCoordinator.swift
// The actor that implements the six estate-lifecycle endpoints for the Community 1.1 daemon (CORE-03).
//
// Each endpoint maps to a method on this actor and returns a JSONValue in the
// MCP tools/call result shape. The coordinator owns:
//   - The LAYOUT directory (parent of estate.sqlite + sidecar files).
//   - Two sidecar files it reads/writes for persistence:
//       estate-metadata.json   (name, schemaVersion, receiptID)
//       operation-state.json   (in-progress migration / cancelled operation)
//   - The daemon's shared CommunityEstateHost, which opens the estate for every coordinator.
//
// Endpoint semantics (all fail-closed per CORE-03):
//
//   inspect   — pure read: resolves current lifecycle state from disk without
//               mutating anything. Priority: in-progress operation → ready
//               (metadata present and estate opens) → needsCreation → corrupt.
//
//   create    — guarded: only advances if inspect returns needsCreation.
//               Opens (and thereby creates) the estate via CommunityEstateHost,
//               writes estate-metadata.json, returns ready.
//
//   open      — guarded: checks the estate file exists and its UUID matches the
//               requested estateID. Returns ready or blocked{reason}.
//
//   migrate   — refused with blocked{migration-interrupted} and persists nothing;
//               no migration source is wired for community builds.
//
//   recover   — refused for every choice with blocked{authority-insufficient}; the
//               community edition has no authority escalation.
//
//   cancel    — marks the current operation as cancelled in operation-state.json
//               and returns cancelled{resumable} truthfully.
//
// CORE-01 (CommunityEstateHost): never creates a replacement estate when the
// file already exists. Checked explicitly before every create call.
//
// Raw SQL errors, file paths, key bytes, and unbounded exception text NEVER
// appear in contract-visible response fields. Diagnosis strings are bounded
// classifications derived from typed Swift errors.

import Foundation
import LocusKit
import AriaMCP
import ServingLib

/// Manages the six estate-lifecycle endpoints for the community daemon.
///
/// Construct one instance per daemon and inject it into `CommunityContractDispatch`.
/// In production the layout URL is `~/Library/Application Support/MOOTx01/`; tests
/// use a per-test temp directory created by `LifecycleScratch`.
///
/// The actor is safe to share across concurrent tool calls. Actor isolation
/// serialises all mutable state (sidecar files, host state).
public actor CommunityEstateLifecycleCoordinator: Sendable {

    // MARK: - Properties

    /// The daemon's shared estate host: the catalog record it names and the
    /// one open every coordinator shares.
    let host: CommunityEstateHost

    /// The daemon's state directory — parent of both sidecar files.
    public let layoutURL: URL

    // Derived paths: computed on access, never stored, because paths are not state.
    var estateURL: URL { host.record.databaseURL }
    var metadataURL: URL  { layoutURL.appendingPathComponent("estate-metadata.json") }
    var operationStateURL: URL { layoutURL.appendingPathComponent("operation-state.json") }

    // MARK: - Init

    /// Construct a coordinator over the daemon's shared estate host.
    ///
    /// - Parameters:
    ///   - host: The estate host; its record names the estate and its open is
    ///     the one every coordinator shares.
    ///   - layoutURL: The daemon's state directory, which contains (or will
    ///     contain) `estate-metadata.json` and `operation-state.json`. Must already exist.
    public init(host: CommunityEstateHost, layoutURL: URL) {
        self.host = host
        self.layoutURL = layoutURL
    }

    // MARK: - Endpoint: inspect

    /// Read the current estate lifecycle state from disk without mutating anything.
    ///
    /// Resolution order (first match wins):
    ///   1. operation-state.json says "migrating" → `migrating{progress}`.
    ///   2. estate.sqlite does not exist → `needsCreation`.
    ///   3. estate.sqlite exists but metadata is absent → try open → `ready` with
    ///      synthesised metadata or `corrupt` on failure.
    ///   4. estate.sqlite exists and metadata is present → try open → `ready` or
    ///      `corrupt` or `blocked{reason}`.
    ///
    /// CORE-01: inspect NEVER creates the estate file, even if the host would
    /// do so on a fresh path. The file-existence check below enforces this.
    public func inspect() async -> JSONValue {
        // 1. In-progress operation takes priority — migration interrupted mid-run
        //    must be surfaced truthfully before anything else.
        if let opState = readOperationState(), opState.kind == .migrating {
            return LifecycleMCPResponse.wrap(
                migratingStateFromPersisted(opState)
            )
        }

        // 2. No estate file → the client must call create.
        guard FileManager.default.fileExists(atPath: estateURL.path) else {
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.needsCreation())
        }

        // 3+4. Estate file exists — attempt to open it to determine state.
        return await tryOpenAndReport()
    }
}
