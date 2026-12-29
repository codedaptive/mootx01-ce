import SwiftUI

#if os(macOS)
extension TransferView {

    // MARK: Transfer counts
    //
    // Renders all five CONTRACT-06 count fields. Never omits any field.
    // Requirement 8: `complete` drives whether the heading shows success
    // or partial state — the view never infers completion from counts alone.

    @ViewBuilder
    func countsView(
        counts: TransferCounts,
        receipt: String?,
        complete: Bool
    ) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            // Heading — explicitly set by caller, never inferred from counts.
            Text(complete
                 ? String(localized: "transfer.counts.complete.heading")
                 : String(localized: "transfer.counts.partial.heading"))
                .font(.headline)
                .foregroundStyle(complete ? Color.primary : Color.orange)
                .accessibilityAddTraits(complete ? [] : .isHeader)

            // All five fields — always rendered when counts are available.
            countRow(
                label: String(localized: "transfer.counts.transferred.label"),
                value: counts.transferred
            )
            countRow(
                label: String(localized: "transfer.counts.skipped.label"),
                value: counts.skipped
            )
            countRow(
                label: String(localized: "transfer.counts.conflicted.label"),
                value: counts.conflicted
            )
            // Excluded: privacy/policy exclusions that occurred during execution.
            countRow(
                label: String(localized: "transfer.counts.excluded.label"),
                value: counts.excluded
            )
            if counts.failed > 0 {
                // Failed shown in red when non-zero to make partial failure visible.
                countRow(
                    label: String(localized: "transfer.counts.failed.label"),
                    value: counts.failed,
                    valueStyle: .red
                )
            } else {
                countRow(
                    label: String(localized: "transfer.counts.failed.label"),
                    value: counts.failed
                )
            }

            // Stable receipt (CONTRACT-08) — only present on true completion.
            if let receipt {
                HStack {
                    Text(String(localized: "transfer.counts.receipt.label"))
                        .foregroundStyle(.secondary)
                        .font(.caption)
                    // Receipt is daemon-issued opaque string; display as
                    // monospaced and selectable so it can be copied into a
                    // support request (R-C21).
                    Text(receipt)
                        .textSelection(.enabled)
                        .font(.caption.monospaced())
                        .foregroundStyle(.secondary)
                }
                .accessibilityLabel(
                    String(localized: "transfer.counts.receipt.accessibility \(receipt)")
                )
            }
        }
    }

    func countRow(
        label: String,
        value: Int,
        valueStyle: Color = .primary
    ) -> some View {
        HStack {
            Text(label)
                .foregroundStyle(.secondary)
                .font(.caption)
            Spacer()
            Text("\(value)")
                .foregroundStyle(valueStyle)
                .font(.caption.monospacedDigit())
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(label): \(value)")
    }
}
#endif
