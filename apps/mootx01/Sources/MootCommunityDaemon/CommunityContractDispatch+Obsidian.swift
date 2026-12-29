// CommunityContractDispatch+Obsidian.swift
// Obsidian-family routing and its fail-closed argument parser (CORE-06).

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Obsidian routing (CORE-06)

    /// Returns `blocked{daemon-blocked}` as ObsidianStatus when no coordinator.
    private var obsidianUnavailableStatus: JSONValue {
        ObsidianStatus.blocked(
            reason: "daemon-blocked",
            checkpointAt: nil,
            recordCount: nil
        ).toJSONValue()
    }

    /// Returns `missing` as ObsidianAuthorization when no coordinator.
    private var obsidianUnavailableAuthorization: JSONValue {
        ObsidianAuthorization.missing.toJSONValue()
    }

    /// Returns `denied{daemon-blocked}` as VaultSelectionOutcome when no coordinator.
    private var obsidianUnavailableSelection: JSONValue {
        VaultSelectionOutcome.denied(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `refused{daemon-blocked}` as ObsidianEnableOutcome when no coordinator.
    private var obsidianUnavailableEnable: JSONValue {
        ObsidianEnableOutcome.refused(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `failed{daemon-blocked}` as ObsidianDisableOutcome when no coordinator.
    private var obsidianUnavailableDisable: JSONValue {
        ObsidianDisableOutcome.failed(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `refused{daemon-blocked}` as ObsidianRetryOutcome when no coordinator.
    private var obsidianUnavailableRetry: JSONValue {
        ObsidianRetryOutcome.refused(reason: "daemon-blocked").toJSONValue()
    }

    func obsidianStatus() async -> JSONValue {
        guard let obs = obsidian else { return obsidianUnavailableStatus }
        return await obs.status()
    }

    func obsidianAuthorization() async -> JSONValue {
        guard let obs = obsidian else { return obsidianUnavailableAuthorization }
        return await obs.authorization()
    }

    func obsidianSelectVault(bookmark: Data, displayName: String) async -> JSONValue {
        guard let obs = obsidian else { return obsidianUnavailableSelection }
        return await obs.selectVault(bookmark: bookmark, displayName: displayName)
    }

    func obsidianEnable() async -> JSONValue {
        guard let obs = obsidian else { return obsidianUnavailableEnable }
        return await obs.enable()
    }

    func obsidianDisable() async -> JSONValue {
        guard let obs = obsidian else { return obsidianUnavailableDisable }
        return await obs.disable()
    }

    func obsidianRetry() async -> JSONValue {
        guard let obs = obsidian else { return obsidianUnavailableRetry }
        return await obs.retry()
    }

    // MARK: - Obsidian argument parser

    /// VaultSelectionArguments: `{"bookmark": <base64-string>, "displayName": <nonempty-string>}`.
    ///
    /// Fail-closed: unknown fields, wrong types, or empty strings → invalidParams.
    /// The `bookmark` field is a base64-encoded string; decode it to Data here
    /// so the coordinator receives the raw bytes (not the base64 string).
    func parseVaultSelectionArguments(_ arguments: JSONValue) throws -> (Data, String) {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_obsidian_select_vault: arguments must be an object")
        }
        let known: Set<String> = ["bookmark", "displayName"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_obsidian_select_vault: unknown argument field '\(key)'")
        }
        // bookmark: nonempty base64-encoded string.
        guard case .string(let bookmarkBase64) = fields["bookmark"],
              !bookmarkBase64.isEmpty,
              let bookmarkData = Data(base64Encoded: bookmarkBase64) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_obsidian_select_vault: 'bookmark' must be a non-empty base64-encoded string")
        }
        // displayName: nonempty string.
        guard case .string(let displayName) = fields["displayName"],
              !displayName.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_obsidian_select_vault: 'displayName' must be a non-empty string")
        }
        return (bookmarkData, displayName)
    }
}
