import Observation
import SwiftUI

/// Observable model that owns all four feature models and drives the workspace
/// sidebar selection. Constructed once per workspace lifetime; feature models
/// are never re-created on section switches.
///
/// Thread safety: @MainActor — all state mutations are confined to the main actor,
/// matching the @Observable + SwiftUI requirement for mutation-on-main.
@MainActor
@Observable
public final class CommunityOperationsWorkspaceModel {

    // MARK: - Section catalog (stable order, explicit IDs)
    //
    // Declared as a constant array so order is fixed at source level.
    // Never derived from locale-sorted strings or dynamic data.
    // Order: Review → Obsidian → Transfer → LAN.

    /// All workspace sections in their declared stable order.
    public let sections: [WorkspaceSection] = [
        WorkspaceSection(
            id: "workspace.review",
            label: String(localized: "Review Center"),
            systemImage: "checklist"
        ),
        WorkspaceSection(
            id: "workspace.obsidian",
            label: String(localized: "Obsidian Sync"),
            systemImage: "arrow.triangle.2.circlepath"
        ),
        WorkspaceSection(
            id: "workspace.transfer",
            label: String(localized: "Transfer"),
            systemImage: "arrow.up.arrow.down.circle"
        ),
        WorkspaceSection(
            id: "workspace.lan",
            label: String(localized: "LAN Control"),
            systemImage: "network"
        ),
    ]

    // MARK: - Active section

    /// The currently selected section ID. Defaults to the first section (Review).
    /// Never set to a value not present in `sections` — callers enforce this via
    /// binding through List selection.
    public var activeSection: String = "workspace.review"

    // MARK: - Feature models (constructed once; survive section switches)
    //
    // Each model is final and held for the entire workspace lifetime.
    // Switching sections sets `activeSection` but does NOT replace these
    // references. State accumulated inside each model (e.g. an in-progress
    // review session, a running transfer job ID) therefore survives navigation.

    /// Review Center model — constructed once from the injected ReviewCenterPort.
    public let reviewModel: ReviewCenterModel

    /// Obsidian Sync model — constructed once from the injected ObsidianSyncPort.
    public let obsidianModel: ObsidianSyncModel

    /// Transfer model — constructed once from the injected TransferPort.
    public let transferModel: TransferModel

    /// LAN Control model — constructed once from the injected LANControlPort.
    public let lanModel: LANControlModel

    // MARK: - Accessibility

    /// Stable accessibility identifier for the workspace container.
    /// The view attaches this to its outermost container so accessibility
    /// trees and UI tests can locate the workspace without relying on a
    /// display-language-sensitive label.
    public let accessibilityIdentifier: String = "community.operations.workspace"

    // MARK: - Init
    //
    // All four ports are REQUIRED. No default arguments are provided — the
    // call site (app-level integration or test harness) is responsible for
    // supplying concrete conformers. This enforces injection discipline at
    // compile time; the workspace never constructs a port itself.

    /// - Parameters:
    ///   - reviewPort:   Injected ReviewCenterPort conformer (DaemonReviewCenterPort in production).
    ///   - obsidianPort: Injected ObsidianSyncPort conformer (DaemonObsidianSyncPort in production).
    ///   - transferPort: Injected TransferPort conformer (DaemonTransferPort in production).
    ///   - lanPort:      Injected LANControlPort conformer (DaemonLANControlPort in production).
    public init(
        reviewPort: any ReviewCenterPort,
        obsidianPort: any ObsidianSyncPort,
        transferPort: any TransferPort,
        lanPort: any LANControlPort
    ) {
        // Each sub-model is constructed once here; never replaced later.
        reviewModel   = ReviewCenterModel(port: reviewPort)
        obsidianModel = ObsidianSyncModel(port: obsidianPort)
        transferModel = TransferModel(port: transferPort)
        lanModel      = LANControlModel(port: lanPort)
    }
}
