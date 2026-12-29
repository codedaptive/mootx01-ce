import SwiftUI

// MARK: - ObsidianSyncView  (Obsidian Synchronization Controls)
//
// macOS-only SwiftUI surface for the Obsidian synchronization controls.
// Renders daemon-supplied state through an injected ObsidianSyncModel.
// No business logic lives here — the model is the sole transformation layer.
//
// Accessibility: every interactive control carries an accessibility label;
// blocked and failed states carry an accessibility value with the humanized
// daemon reason. String(localized:) for all display strings — zero
// unlocalized text.
//
// Human-language law (R-C19): every daemon reason code is presented through
// CommunityDaemonReason — the human explanation is the visible caption and
// the accessibility value; the machine code renders only as the labeled
// selectable "Reason code:" caption.
//
// The `.task` modifier loads both status and authorization on appear, matching
// the model's dual-load requirement. The model's `isOperationInFlight` flag
// is respected to disable all controls during in-flight operations.

#if os(macOS)
@MainActor
public struct ObsidianSyncView: View {

    // @Bindable so future two-way bindings (e.g. pending selection draft) compile
    // cleanly. All current mutations flow through async model methods.
    @Bindable var model: ObsidianSyncModel

    public init(model: ObsidianSyncModel) {
        self.model = model
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            authorizationSection
            syncStatusSection
            controlsSection
        }
        .padding()
        .task {
            await model.loadStatus()
            await model.loadAuthorizationState()
        }
    }

    /// Labeled technical detail ("Reason code: …") rendered under a human
    /// explanation. Selectable so a support request can carry the daemon's
    /// exact word; the code itself is never the primary display language.
    func reasonCodeDetail(_ presented: CommunityDaemonReason) -> some View {
        Text(presented.technicalDetail)
            .font(.caption2.monospaced())
            .foregroundStyle(.secondary)
            .textSelection(.enabled)
    }
}
#endif
