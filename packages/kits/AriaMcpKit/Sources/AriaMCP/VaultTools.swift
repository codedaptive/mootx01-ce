import AriaMCPWire

// VaultTools.swift
//
// The VaultKit control surface on AriaMCP — the `moot_vault_*` tool
// family that exposes VaultKit's `VaultBridge` (export / import / status)
// plus drift detection (`moot_vault_reconcile`) and a candidate-enqueue
// seam. Reached through the selected v2 data-mobility provider.
//
// ## Drift detection stamps its own hashes
//
// VaultKit's note export writes NO per-note content hash: `DrawerMapping`
// writes no hash frontmatter key, and `NoteIR.Attachment.contentHash` is
// attachment-only and unused on note export. So this layer computes the
// stamps (`exportStamps`, `hashAllNotes`), and VaultKit's codec
// (`VaultExportManifest`) reads and merges them into the sidecar manifest
// at `.moot/export-manifest.json` inside the vault — a hidden directory,
// so `ObsidianAdapter`'s `.skipsHiddenFiles` enumerator never mis-reads it
// as a note on re-import. The manifest maps each stamped note's
// vault-relative path to its SHA-256. SHA-256 (CryptoKit, an Apple system
// framework already used across the repo) is the file-IDENTITY hash —
// exact content-change detection — not a semantic fingerprint; the
// substrate's SimHash/Fingerprint primitives answer a different question
// and are not what drift needs.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import VaultKit

/// Namespace for the vault tool surface. No instances.
enum VaultTools {

    /// Maximum number of vault jobs (import or export) that may run concurrently.
    ///
    /// Each vault job spawns an unstructured Task that performs potentially
    /// expensive filesystem and estate work. Without a cap an attacker with
    /// access to the local MCP server can issue back-to-back vault calls to
    /// exhaust memory and I/O bandwidth. Four concurrent jobs is generous for
    /// any legitimate single-user workflow; the cap is checked against the live
    /// running-job count before registration so it is enforced per-process.
    static let maxConcurrentVaultJobs = 4
}
