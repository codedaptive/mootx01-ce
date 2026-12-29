// Kept over 150 lines: every port method reads the actor's private caller box and selections, and
// extensions in other files cannot reach private stored properties.
import Foundation
import MootCommunityGateway
#if os(macOS)
import AppKit
#endif

public actor DaemonTransferPort: TransferPort {
    struct ScopeChoice: Sendable {
        let token: String
        let candidateCount: Int
        let description: String
    }

    private let callerBox: CommunityFeatureCallerBox
    private let chooseImportSource: CommunityLocationChooser
    private let chooseExportDestination: CommunityLocationChooser
    private let makeBookmark: CommunityBookmarkCreator
    private var importSelection: (url: URL, bookmark: Data)?
    private var exportSelection: (url: URL, bookmark: Data)?

    public init(callerBox: CommunityFeatureCallerBox) {
        #if os(macOS)
        self.init(
            callerBox: callerBox,
            chooseImportSource: { await Self.runImportPanel() },
            chooseExportDestination: { await Self.runExportPanel() },
            makeBookmark: defaultCommunityBookmarkCreator
        )
        #else
        self.init(
            callerBox: callerBox,
            chooseImportSource: { nil },
            chooseExportDestination: { nil },
            makeBookmark: defaultCommunityBookmarkCreator
        )
        #endif
    }

    init(
        callerBox: CommunityFeatureCallerBox,
        chooseImportSource: @escaping CommunityLocationChooser,
        chooseExportDestination: @escaping CommunityLocationChooser,
        makeBookmark: @escaping CommunityBookmarkCreator
    ) {
        self.callerBox = callerBox
        self.chooseImportSource = chooseImportSource
        self.chooseExportDestination = chooseExportDestination
        self.makeBookmark = makeBookmark
    }

    public func selectImportSource() async -> ImportSourceOutcome {
        #if os(macOS)
        guard let selected = await chooseImportSource() else { return .cancelled }
        guard let bookmark = try? makeBookmark(selected, daemonBookmarkOptions) else {
            return .denied(reason: "source-authorization-unavailable")
        }
        guard let object = await callerBox.call("moot_community_transfer_import_source", arguments: [
            "bookmark": .string(bookmark.base64EncodedString()),
            "displayName": .string(selected.lastPathComponent),
        ])?.objectValue else { return .denied(reason: "daemon-unavailable-or-malformed") }
        guard object["outcome"]?.stringValue == "selected",
              let formatValue = object["format"],
              let format = Self.format(formatValue) else {
            return .denied(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
        importSelection = (selected, bookmark)
        return .selected(sourceURL: selected, format: format)
        #else
        return .denied(reason: "source-selection-unavailable")
        #endif
    }

    public func planImport(sourceURL: URL) async -> ImportPlanOutcome {
        guard let selection = importSelection, selection.url == sourceURL else {
            return .failed(reason: "source-authorization-unavailable")
        }
        guard let object = await callerBox.call("moot_community_transfer_import_plan", arguments: [
            "bookmark": .string(selection.bookmark.base64EncodedString()),
        ])?.objectValue else { return .failed(reason: "daemon-unavailable-or-malformed") }
        if object["outcome"]?.stringValue == "planned",
           let value = object["plan"], let plan = Self.plan(value) {
            return .planned(plan)
        }
        return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
    }

    public func executeImport(planToken: String) async -> ImportExecutionOutcome {
        guard let object = await callerBox.call("moot_community_transfer_import_execute", arguments: [
            "planToken": .string(planToken),
        ])?.objectValue else { return .failed(reason: "daemon-unavailable-or-malformed") }
        switch object["outcome"]?.stringValue {
        case "submitted":
            guard let id = object["jobID"]?.stringValue, !id.isEmpty else {
                return .failed(reason: "malformed-daemon-response")
            }
            return .submitted(jobID: TransferJobID(id: id))
        case "denied": return .denied(reason: object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    public func selectExportDestination() async -> ExportDestinationOutcome {
        #if os(macOS)
        guard let selected = await chooseExportDestination() else { return .cancelled }
        let authorityURL = selected.deletingLastPathComponent()
        guard let bookmark = try? makeBookmark(authorityURL, daemonBookmarkOptions) else {
            return .denied(reason: "destination-authorization-unavailable")
        }
        guard let object = await callerBox.call("moot_community_transfer_export_destination", arguments: [
            "bookmark": .string(bookmark.base64EncodedString()),
            "fileName": .string(selected.lastPathComponent),
        ])?.objectValue else { return .denied(reason: "daemon-unavailable-or-malformed") }
        guard object["outcome"]?.stringValue == "selected" else {
            return .denied(reason: object["reason"]?.stringValue ?? "daemon-refused")
        }
        exportSelection = (selected, bookmark)
        return .selected(destinationURL: selected)
        #else
        return .denied(reason: "destination-selection-unavailable")
        #endif
    }

    public func selectExportScope() async -> ExportScopeOutcome {
        guard let object = await callerBox.call("moot_community_transfer_export_scopes")?.objectValue,
              let values = object["scopes"]?.arrayValue,
              let choices = all(values, transform: Self.scope),
              !choices.isEmpty else { return .cancelled }
        #if os(macOS)
        let selectedIndex: Int? = await MainActor.run {
            let alert = NSAlert()
            alert.messageText = String(localized: "Choose export scope")
            alert.informativeText = String(localized: "Only daemon-approved, policy-eligible records can be exported.")
            alert.addButton(withTitle: String(localized: "Choose"))
            alert.addButton(withTitle: String(localized: "Cancel"))
            let picker = NSPopUpButton(frame: NSRect(x: 0, y: 0, width: 360, height: 28))
            picker.addItems(withTitles: choices.map(\.description))
            alert.accessoryView = picker
            return alert.runModal() == .alertFirstButtonReturn ? picker.indexOfSelectedItem : nil
        }
        guard let selectedIndex, choices.indices.contains(selectedIndex) else { return .cancelled }
        let choice = choices[selectedIndex]
        return .selected(
            scopeToken: choice.token,
            candidateCount: choice.candidateCount,
            description: choice.description
        )
        #else
        return .cancelled
        #endif
    }

    public func planExport(destinationURL: URL, scopeToken: String) async -> ExportPlanOutcome {
        guard let selection = exportSelection, selection.url == destinationURL else {
            return .failed(reason: "destination-authorization-unavailable")
        }
        guard let object = await callerBox.call("moot_community_transfer_export_plan", arguments: [
            "bookmark": .string(selection.bookmark.base64EncodedString()),
            "fileName": .string(selection.url.lastPathComponent),
            "scopeToken": .string(scopeToken),
        ])?.objectValue else { return .failed(reason: "daemon-unavailable-or-malformed") }
        if object["outcome"]?.stringValue == "planned",
           let value = object["plan"], let plan = Self.plan(value) {
            return .planned(plan)
        }
        return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
    }

    public func executeExport(planToken: String) async -> ExportExecutionOutcome {
        guard let object = await callerBox.call("moot_community_transfer_export_execute", arguments: [
            "planToken": .string(planToken),
        ])?.objectValue else { return .failed(reason: "daemon-unavailable-or-malformed") }
        switch object["outcome"]?.stringValue {
        case "submitted":
            guard let id = object["jobID"]?.stringValue, !id.isEmpty else {
                return .failed(reason: "malformed-daemon-response")
            }
            return .submitted(jobID: TransferJobID(id: id))
        case "denied": return .denied(reason: object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    public func loadJobStatus(jobID: TransferJobID) async -> TransferJobStatusOutcome {
        guard let object = await callerBox.call("moot_community_transfer_job_status", arguments: [
            "jobID": .string(jobID.id),
        ])?.objectValue else { return .failed(reason: "daemon-unavailable-or-malformed") }
        switch object["outcome"]?.stringValue {
        case "status":
            guard let returnedID = object["jobID"]?.stringValue,
                  returnedID == jobID.id,
                  let stateValue = object["jobState"],
                  let state = Self.jobState(stateValue) else {
                return .failed(reason: "job-identity-or-payload-mismatch")
            }
            return .status(jobID: jobID, state: state)
        case "notFound": return .notFound
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    public func cancelJob(jobID: TransferJobID) async -> CancelJobOutcome {
        guard let object = await callerBox.call("moot_community_transfer_job_cancel", arguments: [
            "jobID": .string(jobID.id),
        ])?.objectValue else { return .failed(reason: "daemon-unavailable-or-malformed") }
        switch object["outcome"]?.stringValue {
        case "cancelled":
            guard let value = object["stage"], let stage = Self.cancellationStage(value) else {
                return .failed(reason: "malformed-daemon-response")
            }
            return .cancelled(stage: stage)
        case "notFound": return .notFound
        case "alreadyComplete": return .alreadyComplete
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }
}
