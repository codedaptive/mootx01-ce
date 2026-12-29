import SwiftUI

#if os(macOS)
extension TransferView {

    // MARK: Plan fields
    //
    // Renders all six CONTRACT-06 plan fields for import or export.
    // Policy-ineligible content discipline: policyExclusionCount is rendered
    // in a dedicated "Excluded" row, never added to estimatedTransferCount.
    // The view never merges these two values.

    enum TransferDirection { case `import`, export }

    @ViewBuilder
    func planFieldsView(plan: TransferPlan, direction: TransferDirection) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(String(localized: "transfer.plan.format.label"))
                    .foregroundStyle(.secondary)
                Text(plan.format.name)
                if !plan.format.recognized {
                    // Unrecognized format is a refusal signal — surface prominently.
                    Text(String(localized: "transfer.plan.format.unrecognized.badge"))
                        .foregroundStyle(.red)
                        .font(.caption)
                        .accessibilityLabel(
                            String(localized: "transfer.plan.format.unrecognized.accessibility")
                        )
                }
            }
            .accessibilityElement(children: .combine)

            planRow(
                label: String(localized: "transfer.plan.candidates.label"),
                value: "\(plan.candidateCount)"
            )

            if plan.conflictCount > 0 {
                planRow(
                    label: String(localized: "transfer.plan.conflicts.label"),
                    value: "\(plan.conflictCount)",
                    valueStyle: .orange
                )
            }

            if plan.invalidCount > 0 {
                planRow(
                    label: String(localized: "transfer.plan.invalid.label"),
                    value: "\(plan.invalidCount)",
                    valueStyle: .orange
                )
            }

            // Policy exclusions — structurally separate from estimatedTransferCount.
            // Never added to "Will transfer" row. Requirement 4.
            if plan.policyExclusionCount > 0 {
                planRow(
                    label: String(localized: "transfer.plan.excluded.label"),
                    value: "\(plan.policyExclusionCount)",
                    valueStyle: .secondary
                )
            }

            // Estimated effect — does NOT include policyExclusionCount.
            let estimatedKey = direction == .import
                ? "transfer.plan.estimated.import.label"
                : "transfer.plan.estimated.export.label"
            planRow(
                label: String(localized: String.LocalizationValue(estimatedKey)),
                value: "\(plan.estimatedTransferCount)"
            )

            if !plan.executionPermitted {
                Text(String(localized: "transfer.plan.execution.refused"))
                    .foregroundStyle(.red)
                    .font(.caption)
                    .accessibilityLabel(
                        String(localized: "transfer.plan.execution.refused.accessibility")
                    )
            }
        }
    }

    func planRow(
        label: String,
        value: String,
        valueStyle: Color = .primary
    ) -> some View {
        HStack {
            Text(label)
                .foregroundStyle(.secondary)
            Spacer()
            Text(value)
                .foregroundStyle(valueStyle)
                .monospacedDigit()
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(label): \(value)")
    }
}
#endif
