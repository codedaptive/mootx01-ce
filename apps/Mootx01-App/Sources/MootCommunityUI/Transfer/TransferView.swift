import SwiftUI

// MARK: - TransferView  (Community Import/Export Workflow)
//
// macOS-only SwiftUI surface for the community import/export workflow.
// Renders daemon-supplied state through an injected TransferModel.
// No business logic lives here — the model is the sole transformation layer.
//
// Accessibility: every interactive control carries an accessibility label;
// refused-plan states carry an accessibility value with the humanized daemon
// reason; disabled controls include an accessibility hint explaining the
// prerequisite. String(localized:) for all display strings — zero
// unlocalized text.
//
// Human-language law (R-C20): every daemon reason code is presented through
// CommunityDaemonReason — the human explanation is the visible caption and
// the accessibility value; the machine code renders only as the labeled
// selectable "Reason code:" caption.
//
// PLAN-BEFORE-MUTATION: the execute buttons are disabled whenever
// model.canExecuteImport / model.canExecuteExport is false. The view never
// evaluates plan.executionPermitted itself — it reads the model's gate.
//
// Policy-ineligible content discipline (requirement 4): the export plan
// section renders policyExclusionCount in a dedicated "Excluded" row and
// estimatedTransferCount in a separate "Will export" row. They are never
// added or merged in the view.

#if os(macOS)
@MainActor
public struct TransferView: View {

    // MARK: - Mode

    /// Which workflow the user is currently viewing.
    enum TransferMode: String, CaseIterable {
        case importMode = "import"
        case exportMode = "export"
    }

    // @Bindable so future two-way bindings compile cleanly. All current
    // mutations flow through async model methods.
    @Bindable var model: TransferModel
    @State private var selectedMode: TransferMode = .importMode

    public init(model: TransferModel) {
        self.model = model
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(String(localized: "transfer.root.label"))
                .font(.title2.bold())
                .accessibilityAddTraits(.isHeader)
                .padding([.top, .horizontal])
            modePicker
            Divider()
            Group {
                switch selectedMode {
                case .importMode: importSection
                case .exportMode: exportSection
                }
            }
            .padding()
        }
        .accessibilityLabel(String(localized: "transfer.root.label"))
    }

    // MARK: - Mode picker

    private var modePicker: some View {
        Picker(
            String(localized: "transfer.mode.picker.label"),
            selection: $selectedMode
        ) {
            Text(String(localized: "transfer.mode.import.label"))
                .tag(TransferMode.importMode)
            Text(String(localized: "transfer.mode.export.label"))
                .tag(TransferMode.exportMode)
        }
        .pickerStyle(.segmented)
        .padding()
        .accessibilityLabel(String(localized: "transfer.mode.picker.accessibility"))
    }
}
#endif
