import Observation
import SwiftUI

// MARK: - CommunityOperationsWorkspaceView  (Operations Workspace)
//
// Complete, self-contained macOS SwiftUI workspace hosting the four shipped
// Community features:
//   • Review Center      (ReviewCenterView / ReviewCenterModel / ReviewCenterPort)
//   • Obsidian Sync      (ObsidianSyncView  / ObsidianSyncModel / ObsidianSyncPort)
//   • Transfer           (TransferView      / TransferModel      / TransferPort)
//   • LAN Control        (LANControlView    / LANControlModel    / LANControlPort)
//
// Navigation: stable sidebar/section navigation. Section identifiers are
// explicit string constants — never derived from locale-sorted strings —
// guaranteeing deterministic order across language settings.
//
// Injection discipline: all four ports are required at init time. No default
// arguments, no singleton construction, no production port instantiation
// inside this file. The view is fully exercisable via injection.
//
// State survival: feature models are owned by CommunityOperationsWorkspaceModel
// and constructed exactly once. Switching between workspace sections does NOT
// destroy or re-create models — in-progress review sessions and running transfer
// jobs survive section switches.
//
// Accessibility: each section entry carries an explicit accessibility label
// and system image. The workspace itself has a stable accessibility identifier.
// All display strings pass through String(localized:) — zero unlocalized text.
//
// Swift 6 / macOS-only: all mutable workspace state is @MainActor-isolated.
// No estate/DB imports; no MootGateway, PersistenceKit, LocusKit, or
// GeniusLocusKit references. No Pro/Fulcrum/iCloud/federation/ProductDock
// references.
//
// Renders its own NavigationSplitView, so it needs no outer navigation container.

// MARK: - CommunityOperationsWorkspaceView

/// The top-level macOS workspace view. Hosts the four Community feature views
/// behind a stable sidebar. The sidebar selection drives `activeSection` in
/// the workspace model; the detail column renders the corresponding feature view.
///
#if os(macOS)
@MainActor
public struct CommunityOperationsWorkspaceView: View {

    /// The workspace model — injected by the call site (no singletons, no
    /// production construction inside this view).
    @Bindable private var workspaceModel: CommunityOperationsWorkspaceModel

    /// - Parameter workspaceModel: the injected workspace model. Never constructed here.
    public init(workspaceModel: CommunityOperationsWorkspaceModel) {
        self.workspaceModel = workspaceModel
    }

    public var body: some View {
        NavigationSplitView {
            sidebar
        } detail: {
            detailView
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(String(localized: "Community operations"))
        .accessibilityIdentifier(workspaceModel.accessibilityIdentifier)
    }

    // MARK: - Sidebar

    /// Sidebar list of workspace sections in their declared stable order.
    /// Selection is a String (the section's stable ID), not a locale-derived value.
    @ViewBuilder
    private var sidebar: some View {
        List(
            workspaceModel.sections,
            selection: Binding(
                get: { workspaceModel.activeSection },
                set: { if let newValue = $0 { workspaceModel.activeSection = newValue } }
            )
        ) { section in
            Label(
                String(localized: String.LocalizationValue(section.label)),
                systemImage: section.systemImage
            )
            .tag(section.id)
            .accessibilityElement(children: .ignore)
            // Each row carries an explicit accessibility label (the localized
            // display name) and an identifier (the stable section ID) so
            // accessibility tools and UI tests can locate rows without relying
            // on display text in any language.
            .accessibilityLabel(String(localized: String.LocalizationValue(section.label)))
            .accessibilityIdentifier(section.id)
        }
        .navigationTitle(String(localized: "Operations"))
    }

    // MARK: - Detail

    /// Renders the feature view for the currently selected section.
    /// The feature model is passed from the workspace model — never re-constructed here —
    /// so state accumulated in the model (in-progress session, running job) survives
    /// switching back and forth between sections.
    @ViewBuilder
    private var detailView: some View {
        switch workspaceModel.activeSection {
        case "workspace.review":
            // ReviewCenterView receives the long-lived reviewModel; navigation
            // into session views within the review feature is handled by the
            // feature view's own NavigationStack.
            ReviewCenterView(model: workspaceModel.reviewModel)
                .accessibilityElement(children: .contain)
                .accessibilityIdentifier("community.operations.review")

        case "workspace.obsidian":
            // ObsidianSyncView is macOS-only (guarded by #if os(macOS) in its
            // own file); this view is also macOS-only so the guard is satisfied.
            ObsidianSyncView(model: workspaceModel.obsidianModel)
                .accessibilityElement(children: .contain)
                .accessibilityIdentifier("community.operations.obsidian")

        case "workspace.transfer":
            // TransferView is macOS-only; same guard logic applies.
            TransferView(model: workspaceModel.transferModel)
                .accessibilityElement(children: .contain)
                .accessibilityIdentifier("community.operations.transfer")

        case "workspace.lan":
            // LANControlView is macOS-only; same guard logic applies.
            LANControlView(model: workspaceModel.lanModel)
                .accessibilityElement(children: .contain)
                .accessibilityIdentifier("community.operations.lan")

        default:
            // Fallback for any unexpected selection value — should never occur
            // because `activeSection` is always set from a section in the catalog.
            ContentUnavailableView(
                String(localized: "Select a section"),
                systemImage: "sidebar.left"
            )
        }
    }
}
#endif
