// CommunityObsidianCoordinator+Authorization.swift
// The moot_community_obsidian_authorization and moot_community_obsidian_select_vault endpoints.
// BOOKMARK HANDLING DECISION
// ───────────────────────────────────────────────────────────────────────────
// The contract specifies `bookmark: base64` in VaultSelectionArguments.
// Dispatch has already base64-decoded it, so the coordinator receives the
// bookmark bytes. CommunityBookmarkResolution resolves them: first as a plain
// bookmark (no security scope, which a separate process cannot resolve;
// S-492), and failing that as UTF-8 text holding a file URL. Only file URLs
// are accepted, and the URL must name an accessible directory. A stale
// bookmark's resolved location is used as is.
//
// The received bookmark bytes are stored in obsidian-authorization.json
// verbatim (base64-encoded for the JSON).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Obsidian")

extension CommunityObsidianCoordinator {

    // MARK: - Endpoint: moot_community_obsidian_authorization

    /// Return the current authorization state.
    ///
    /// - missing:      No vault has been selected (obsidian-authorization.json absent).
    /// - valid:        Vault selected and authorization is current.
    /// - needsRenewal: Vault was authorized but access was revoked/expired.
    public func authorization() async -> JSONValue {
        guard let auth = readAuthorization(), auth.estateID == handle.estateUUID else {
            return ObsidianAuthorization.missing.toJSONValue()
        }
        if auth.needsRenewal, let reason = auth.renewalReason {
            return ObsidianAuthorization.needsRenewal(
                vaultURL: auth.vaultURL,
                displayName: auth.displayName,
                reason: reason
            ).toJSONValue()
        }
        return ObsidianAuthorization.valid(
            vaultURL: auth.vaultURL,
            displayName: auth.displayName
        ).toJSONValue()
    }

    // MARK: - Endpoint: moot_community_obsidian_select_vault

    /// Select a vault from a base64-encoded bookmark and a display name.
    ///
    /// Bookmark resolution (see BOOKMARK HANDLING DECISION):
    /// CommunityBookmarkResolution turns the bookmark bytes into a file URL,
    /// which must point to an accessible directory. If it does not, returns
    /// denied.
    ///
    /// On success:
    ///   - Writes obsidian-authorization.json with the resolved URL.
    ///   - Returns selected{vaultURL, displayName}.
    ///
    /// On failure (bookmark invalid or not a directory):
    ///   - Returns denied{vault-authorization-missing}.
    public func selectVault(bookmark: Data, displayName: String) async -> JSONValue {
        guard case let (vaultURL, isStale)? = CommunityBookmarkResolution.resolve(bookmark) else {
            log.error("obsidian: select_vault: bookmark does not decode to a file URL")
            return VaultSelectionOutcome.denied(reason: "vault-authorization-missing").toJSONValue()
        }
        if isStale {
            log.info("obsidian: select_vault: bookmark is stale; using its resolved location: \(vaultURL.path, privacy: .public)")
        }

        // Verify the URL resolves to an accessible directory.
        var isDir: ObjCBool = false
        guard
            FileManager.default.fileExists(atPath: vaultURL.path, isDirectory: &isDir),
            isDir.boolValue
        else {
            log.error("obsidian: select_vault: vault path is not an accessible directory: \(vaultURL.path, privacy: .public)")
            return VaultSelectionOutcome.denied(reason: "vault-authorization-missing").toJSONValue()
        }

        // Persist the authorization.
        let auth = PersistedAuthorization(
            estateID: handle.estateUUID,
            vaultURL: vaultURL.absoluteString,
            displayName: displayName,
            bookmarkData: bookmark.base64EncodedString(),
            needsRenewal: false,
            renewalReason: nil
        )
        writeAuthorization(auth)
        log.info("obsidian: vault selected: \(displayName, privacy: .public) at \(vaultURL.path, privacy: .public)")
        return VaultSelectionOutcome.selected(
            vaultURL: vaultURL.absoluteString,
            displayName: displayName
        ).toJSONValue()
    }
}
