import SwiftUI

#if os(macOS)
extension TransferView {

    // MARK: Cancellation stage
    //
    // Requirement 6: three distinct cases rendered verbatim.
    // "After commit" explicitly states work was committed — never collapsed
    // into a single "cancelled" label that could hide committed mutations.

    @ViewBuilder
    func cancellationStageView(stage: CancellationStage) -> some View {
        switch stage {
        case .beforeCommit:
            // No estate mutation occurred — requirement 4 verified at runtime.
            Text(String(localized: "transfer.cancel.stage.before.commit"))
                .accessibilityLabel(
                    String(localized: "transfer.cancel.stage.before.commit.accessibility")
                )
        case .duringCommit(let partial):
            VStack(alignment: .leading, spacing: 4) {
                Text(String(localized: "transfer.cancel.stage.during.commit"))
                    .foregroundStyle(.orange)
                    .accessibilityLabel(
                        String(localized: "transfer.cancel.stage.during.commit.accessibility")
                    )
                // Show partial counts — requirement 6.
                countsView(counts: partial, receipt: nil, complete: false)
            }
        case .afterCommit(let counts):
            VStack(alignment: .leading, spacing: 4) {
                // Explicitly states work was committed before cancellation.
                Text(String(localized: "transfer.cancel.stage.after.commit"))
                    .foregroundStyle(.orange)
                    .accessibilityLabel(
                        String(localized: "transfer.cancel.stage.after.commit.accessibility")
                    )
                countsView(counts: counts, receipt: nil, complete: false)
            }
        }
    }
}
#endif
