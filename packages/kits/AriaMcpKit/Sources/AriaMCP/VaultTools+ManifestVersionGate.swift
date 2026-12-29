// VaultTools+ManifestVersionGate.swift
//
// The manifest version check export and reconcile apply run before they
// write anything.

import VaultKit

extension VaultTools {

    /// Throw when `manifest` has a version newer than this build's
    /// `VaultExportManifest.schemaVersion`; return for no manifest, a legacy
    /// one (no version) or a known version.
    ///
    /// `VaultExportManifest.merge` refuses a newer manifest too, but only
    /// when it runs, which is after the caller's writes: the export has
    /// written its notes and a reconcile apply has written to the estate by
    /// then. Callers run this first, so a manifest no merge would accept
    /// stops the operation before it changes the vault or the estate. The
    /// message is the text VaultKit's merge throws, so a refusal reads the
    /// same whichever check fires.
    static func requireMergeableManifest(_ manifest: VaultExportManifest?) throws {
        guard let version = manifest?.version, version > VaultExportManifest.schemaVersion else { return }
        throw VaultKitError.adapterError(
            "The export manifest has version \(version), newer than \(VaultExportManifest.schemaVersion), so it is left unchanged")
    }
}
