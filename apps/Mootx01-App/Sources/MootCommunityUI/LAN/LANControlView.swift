import SwiftUI

// MARK: - LANControlView  (Portable LAN Controls)
//
// macOS-only SwiftUI surface for the portable LAN controls.
// Renders daemon-confirmed state through an injected LANControlModel.
// No business logic lives here — the model is the sole transformation layer.
//
// CRITICAL: no import of MootGateway, CommunityAppModel, or any LAN server
// runtime. This view observes the injected model only.
//
// Accessibility: every interactive control carries an accessibility label and
// consequence hint. Blocked/failed states carry an accessibility value with
// the humanized daemon reason (CommunityDaemonReason); the machine code is
// rendered only as a labeled, selectable technical caption (census R-C22).
// String(localized:) for all display strings.
//
// Requirement 5: ineligible count is rendered in a separate row labeled
// "excluded" — it is never added to the eligible count row.
// Requirement 7: stop button does not optimistically label itself "stopped";
// the status section reflects the confirmed stop from the model.
// Requirement 8: no control in this view bypasses the model — all mutations
// flow through the model's async methods which enforce the fail-closed contract.

#if os(macOS)
@MainActor
public struct LANControlView: View {

    @Bindable var model: LANControlModel

    public init(model: LANControlModel) {
        self.model = model
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            policySection
            statusSection
            controlsSection
        }
        .padding()
        .task {
            await model.loadServingStatus()
            await model.loadServingPolicy()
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
