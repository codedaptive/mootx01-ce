import Foundation
import MootCommunityGateway
#if os(macOS)
import AppKit
#endif

public actor DaemonObsidianSyncPort: ObsidianSyncPort {
    private let callerBox: CommunityFeatureCallerBox
    private let chooseVault: CommunityLocationChooser
    private let makeBookmark: CommunityBookmarkCreator

    public init(callerBox: CommunityFeatureCallerBox) {
        #if os(macOS)
        self.init(
            callerBox: callerBox,
            chooseVault: { await Self.runVaultPanel() },
            makeBookmark: defaultCommunityBookmarkCreator
        )
        #else
        self.init(callerBox: callerBox, chooseVault: { nil }, makeBookmark: defaultCommunityBookmarkCreator)
        #endif
    }

    init(
        callerBox: CommunityFeatureCallerBox,
        chooseVault: @escaping CommunityLocationChooser,
        makeBookmark: @escaping CommunityBookmarkCreator
    ) {
        self.callerBox = callerBox
        self.chooseVault = chooseVault
        self.makeBookmark = makeBookmark
    }

    #if os(macOS)
    private static func runVaultPanel() async -> URL? {
        await MainActor.run {
            let panel = NSOpenPanel()
            panel.canChooseDirectories = true
            panel.canChooseFiles = false
            panel.allowsMultipleSelection = false
            panel.canCreateDirectories = true
            return panel.runModal() == .OK ? panel.url : nil
        }
    }
    #endif

    public func loadStatus() async -> ObsidianSyncStatus {
        guard let object = await callerBox.call("moot_community_obsidian_status")?.objectValue else {
            return .blocked(reason: "daemon-unavailable-or-malformed")
        }
        return Self.status(object) ?? .blocked(reason: "malformed-daemon-response")
    }

    public func loadLastCheckpoint() async -> ObsidianCheckpoint? {
        guard let object = await callerBox.call("moot_community_obsidian_status")?.objectValue else {
            return nil
        }
        return Self.checkpoint(object)
    }

    public func loadAuthorizationState() async -> ObsidianAuthorizationState {
        guard let object = await callerBox.call("moot_community_obsidian_authorization")?.objectValue,
              let state = object["state"]?.stringValue else { return .missing }
        switch state {
        case "valid":
            guard let url = url(object["vaultURL"]), let name = object["displayName"]?.stringValue else {
                return .missing
            }
            return .valid(vaultURL: url, displayName: name)
        case "needsRenewal":
            guard let url = url(object["vaultURL"]),
                  let name = object["displayName"]?.stringValue,
                  let reason = object["reason"]?.stringValue else { return .missing }
            return .needsRenewal(vaultURL: url, displayName: name, reason: reason)
        default: return .missing
        }
    }

    public func selectVault() async -> VaultSelectionOutcome {
        #if os(macOS)
        guard let selected = await chooseVault() else { return .cancelled }
        guard let bookmark = try? makeBookmark(selected, daemonBookmarkOptions) else {
            return .denied(reason: "vault-authorization-unavailable")
        }
        guard let object = await callerBox.call("moot_community_obsidian_select_vault", arguments: [
            "bookmark": .string(bookmark.base64EncodedString()),
            "displayName": .string(selected.lastPathComponent),
        ])?.objectValue else { return .denied(reason: "daemon-unavailable-or-malformed") }
        if object["outcome"]?.stringValue == "selected",
           let acceptedURL = url(object["vaultURL"]),
           let name = object["displayName"]?.stringValue {
            return .selected(vaultURL: acceptedURL, displayName: name)
        }
        return .denied(reason: object["reason"]?.stringValue ?? "daemon-refused")
        #else
        return .denied(reason: "vault-selection-unavailable")
        #endif
    }

    public func enableSync() async -> ObsidianEnableOutcome {
        guard let object = await callerBox.call("moot_community_obsidian_enable")?.objectValue else {
            return .failed(reason: "daemon-unavailable-or-malformed")
        }
        switch object["outcome"]?.stringValue {
        case "enabled": return .enabled
        case "refused": return .refused(reason: object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    public func disableSync() async -> ObsidianDisablementReport {
        guard let object = await callerBox.call("moot_community_obsidian_disable")?.objectValue else {
            return .failed(reason: "daemon-unavailable-or-malformed")
        }
        switch object["outcome"]?.stringValue {
        case "disabledOnly": return .disabledOnly
        case "disabledAndRemoved": return .disabledAndRemoved
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    public func retrySync() async -> ObsidianRetryOutcome {
        guard let object = await callerBox.call("moot_community_obsidian_retry")?.objectValue else {
            return .failed(reason: "daemon-unavailable-or-malformed")
        }
        switch object["outcome"]?.stringValue {
        case "restarted": return .restarted
        case "refused": return .refused(reason: object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }
}
