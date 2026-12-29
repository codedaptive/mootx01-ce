// Kept over 150 lines: its six private row and banner views are used only by ReviewSessionView,
// so they stay private beside the one view that uses them.

import SwiftUI

// MARK: - ReviewSessionView

/// The session view for one review kind. Shows ordered sections, proposed
/// actions, duplicate groups, and a complete button.
struct ReviewSessionView: View {
    let kind: ReviewSessionKind
    @Bindable var model: ReviewCenterModel

    var body: some View {
        Group {
            if model.isLoadingSession {
                ProgressView(String(localized: "Loading review session…"))
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityLabel(String(localized: "Loading review session"))
            } else if let session = model.activeSession, session.kind == kind {
                sessionContent(session: session)
            } else if let reason = model.sessionBlockReason {
                // A human sentence, with the exact code as a selectable
                // detail (R-C15).
                let presented = ReviewSessionBlockedPresentation(reason: reason)
                ContentUnavailableView {
                    Label(String(localized: "Session Unavailable"),
                          systemImage: "exclamationmark.triangle")
                } description: {
                    Text(presented.explanation)
                } actions: {
                    Text(presented.technicalDetail)
                        .font(.caption2.monospaced())
                        .foregroundStyle(.secondary)
                        .textSelection(.enabled)
                }
                .accessibilityLabel(presented.accessibilityLabel)
            } else {
                ContentUnavailableView(
                    String(localized: "No Session"),
                    systemImage: "checklist",
                    description: Text(String(localized: "No review session loaded"))
                )
            }
        }
        .navigationTitle(sessionTitle)
        .task {
            await model.loadSession(kind: kind)
        }
    }

    private var sessionTitle: String {
        switch kind {
        case .morning:  String(localized: "Morning Review")
        case .endOfDay: String(localized: "End of Day Review")
        case .weekly:   String(localized: "Weekly Review")
        }
    }

    @ViewBuilder
    private func sessionContent(session: ReviewSession) -> some View {
        // Completion receipt overlay takes priority.
        if let receipt = model.completionReceipt {
            ReviewCompletionReceiptView(receipt: receipt)
        } else {
            List {
                // Records outside the caller's unlock: a count only (R-363).
                if let skipped = ReviewSkippedCountPresentation(skippedCount: session.skippedCount) {
                    Section {
                        Text(skipped.text)
                            .foregroundStyle(.secondary)
                            .accessibilityLabel(skipped.accessibilityLabel)
                    }
                }

                // Ordered sections — daemon order preserved; no re-sort.
                if !session.orderedSections.isEmpty {
                    ForEach(session.orderedSections) { section in
                        ReviewSectionView(section: section)
                    }
                } else {
                    Section {
                        Text(String(localized: "No items in this review"))
                            .foregroundStyle(.secondary)
                            .accessibilityLabel(
                                String(localized: "This review has no items"))
                    }
                }

                if !session.proposedActions.isEmpty {
                    Section(String(localized: "Proposed Actions")) {
                        ForEach(session.proposedActions) { action in
                            ReviewActionRowView(action: action, model: model)
                        }
                    }
                }

                if !session.duplicateGroups.isEmpty {
                    Section(String(localized: "Duplicate Groups")) {
                        ForEach(session.duplicateGroups) { group in
                            DuplicateGroupRowView(group: group, model: model)
                        }
                    }
                }
            }
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button(String(localized: "Complete Review")) {
                        Task { await model.completeSession() }
                    }
                    .accessibilityLabel(String(localized: "Complete this review"))
                }
            }
            // Action outcome alert — surfaces the daemon's outcome without
            // optimistic false success.
            .overlay(alignment: .bottom) {
                if let outcome = model.lastActionOutcome {
                    ActionOutcomeBanner(outcome: outcome) {
                        model.dismissActionOutcome()
                    }
                    .padding()
                    .transition(.move(edge: .bottom).combined(with: .opacity))
                }
            }
            .animation(.default, value: model.lastActionOutcome != nil)
            // Completion failure surfacing inside sessionContent.
            // When completeSession() fails the model sets lastCompletionFailureReason
            // but keeps activeSession non-nil, so the outer ReviewSessionView if/else
            // chain never reaches sessionBlockReason. This overlay shows the failure
            // while the session content remains visible so the user can retry.
            .overlay(alignment: .top) {
                if let reason = model.lastCompletionFailureReason {
                    CompletionFailureBanner(reason: reason) {
                        model.dismissCompletionFailure()
                    }
                    .padding()
                    .transition(.move(edge: .top).combined(with: .opacity))
                }
            }
            .animation(.default, value: model.lastCompletionFailureReason != nil)
        }
    }
}

// MARK: - ReviewSectionView

private struct ReviewSectionView: View {
    let section: ReviewSessionSection

    var body: some View {
        Section(section.title) {
            if section.items.isEmpty {
                Text(String(localized: "No items in this section"))
                    .foregroundStyle(.secondary)
                    .accessibilityLabel(
                        String(localized: "Section \(section.title) has no items"))
            } else {
                ForEach(section.items) { item in
                    VStack(alignment: .leading, spacing: 2) {
                        Text(item.subject).font(.body)
                        if !item.detail.isEmpty {
                            Text(item.detail).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                    .accessibilityElement(children: .combine)
                    .accessibilityLabel(
                        item.detail.isEmpty
                            ? item.subject
                            : "\(item.subject): \(item.detail)")
                }
            }
        }
    }
}

// MARK: - ReviewActionRowView

/// One proposed action row. Shows the expected effect BEFORE the user
/// confirms, satisfying requirement 3. Includes reversal control when
/// the daemon says reversal is available.
private struct ReviewActionRowView: View {
    let action: ReviewAction
    @Bindable var model: ReviewCenterModel

    private var isPending: Bool { model.pendingAction?.id == action.id }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            // Expected-effect description — always shown before confirmation.
            Text(action.expectedEffect)
                .font(.body)
                .accessibilityLabel(
                    String(localized: "Action: \(action.expectedEffect)"))

            HStack(spacing: 12) {
                Button(String(localized: "Apply")) {
                    model.selectAction(action)
                    Task { await model.applyPendingAction() }
                }
                .disabled(model.isApplyingAction)
                .accessibilityLabel(
                    String(localized: "Apply action: \(action.expectedEffect)"))

                // Reversal control — only visible when daemon says reversal
                // remains available. The view never infers availability itself.
                if action.isReversible && action.reversalAvailable {
                    Button(String(localized: "Reverse")) {
                        Task { await model.reverseAction(action) }
                    }
                    .disabled(model.isApplyingAction)
                    .foregroundStyle(.orange)
                    .accessibilityLabel(
                        String(localized: "Reverse action: \(action.expectedEffect)"))
                    .accessibilityHint(
                        String(localized: "Reversal is currently available"))
                } else if action.isReversible && !action.reversalAvailable {
                    // Disabled reversal button shows the feature exists but is
                    // not currently available — honest state, not hidden.
                    Button(String(localized: "Reverse")) {}
                        .disabled(true)
                        .foregroundStyle(.secondary)
                        .accessibilityLabel(
                            String(localized: "Reverse action: \(action.expectedEffect)"))
                        .accessibilityValue(
                            String(localized: "Reversal not available"))
                }
            }
        }
        .padding(.vertical, 4)
    }
}

// MARK: - DuplicateGroupRowView

/// One duplicate group row. Shows which records are involved and presents
/// only the daemon-approved resolution choices (requirement 6).
private struct DuplicateGroupRowView: View {
    let group: DuplicateGroup
    @Bindable var model: ReviewCenterModel

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(group.reason)
                .font(.subheadline)

            // Involved records — a human count as the primary description
            // (CONTRACT-04 carries no record subjects; census CD-3), then the
            // full identifiers, labeled and copyable, so the user can inspect
            // the exact records the daemon grouped.
            Text(ReviewDuplicatePresentation.involvedSummary(group.involvedRecordIDs))
                .font(.caption)
                .foregroundStyle(.secondary)
            Text(ReviewDuplicatePresentation.recordIDLine(group.involvedRecordIDs))
                .font(.caption2.monospaced())
                .foregroundStyle(.secondary)
                .textSelection(.enabled)
                .accessibilityLabel(
                    ReviewDuplicatePresentation.recordIDsAccessibilityLabel(
                        count: group.involvedRecordIDs.count))

            // Only daemon-approved choices — no model-invented alternatives.
            Text(String(localized: "Resolution choices:"))
                .font(.subheadline.weight(.medium))

            ForEach(group.resolutionChoices) { choice in
                Button(choice.description) {
                    model.pendingGroupID = group.id
                    model.pendingChoiceID = choice.id
                    Task {
                        await model.resolveGroup(groupID: group.id, choiceID: choice.id)
                    }
                }
                .buttonStyle(.borderless)
                .accessibilityLabel(
                    String(localized: "Resolution: \(choice.description)"))
                .accessibilityHint(
                    String(localized: "Submits this choice to the daemon"))
            }
        }
        .padding(.vertical, 4)
        .accessibilityElement(children: .contain)
    }
}

// MARK: - ReviewCompletionReceiptView

/// Shown when a session has been completed. Displays the daemon's receipt
/// (requirement 8).
private struct ReviewCompletionReceiptView: View {
    let receipt: ReviewCompletionReceipt

    private static let dateFormatter: DateFormatter = {
        let f = DateFormatter()
        f.dateStyle = .medium
        f.timeStyle = .short
        return f
    }()

    var body: some View {
        VStack(spacing: 20) {
            Image(systemName: "checkmark.circle.fill")
                .font(.system(size: 64))
                .foregroundStyle(.green)
                .accessibilityHidden(true)

            Text(String(localized: "Review Completed"))
                .font(.title2.weight(.semibold))
                .accessibilityAddTraits(.isHeader)

            // Completion time from the daemon's receipt.
            Text(Self.dateFormatter.string(from: receipt.completedAt))
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .accessibilityLabel(
                    String(localized: "Completed at \(Self.dateFormatter.string(from: receipt.completedAt))"))

            if !receipt.summary.isEmpty {
                Text(receipt.summary)
                    .font(.body)
                    .multilineTextAlignment(.center)
                    .padding(.horizontal)
                    .accessibilityLabel(receipt.summary)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .accessibilityElement(children: .contain)
    }
}

// MARK: - CompletionFailureBanner

/// Non-modal banner surfacing a completion failure while the session
/// remains visible. Reuses the same material/rounded-rect pattern as
/// ActionOutcomeBanner so both banners are visually consistent. Shown at
/// the top of sessionContent (action outcomes anchor at the bottom) to
/// prevent overlap when both are present simultaneously.
private struct CompletionFailureBanner: View {
    let reason: String
    let dismiss: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: "xmark.circle.fill")
                .foregroundStyle(.red)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "review.completion.failed.title"))
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.primary)
                    .accessibilityAddTraits(.isHeader)
                // Human body first; the daemon's reason (a machine slug under
                // CD-1) follows as labeled, selectable technical detail.
                Text(ReviewOutcomePresentation.completionFailureBody)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text(ReviewOutcomePresentation.completionFailureDetail(reason: reason))
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .textSelection(.enabled)
            }
            Spacer()
            Button(String(localized: "Dismiss")) { dismiss() }
                .font(.subheadline)
                .accessibilityLabel(String(localized: "Dismiss completion failure"))
        }
        .padding()
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 12))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(
            String(localized: "review.completion.failed.a11y \(reason)")
        )
    }
}

// MARK: - ActionOutcomeBanner

/// Non-modal banner surfacing the daemon's action outcome — never optimistic
/// false success (requirement 4).
private struct ActionOutcomeBanner: View {
    let outcome: ReviewActionOutcome
    let dismiss: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: outcomeIcon)
                .foregroundStyle(outcomeColor)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(ReviewOutcomePresentation.message(for: outcome))
                    .font(.subheadline)
                    .foregroundStyle(.primary)
                // A human explanation of a recognized reason or of the
                // skipped-record count, when there is one.
                if let explanation = ReviewOutcomePresentation.explanation(for: outcome) {
                    Text(explanation)
                        .font(.subheadline)
                        .foregroundStyle(.primary)
                }
                // The daemon's own reason (a machine slug under CD-1) as
                // labeled, selectable technical detail — never interpolated
                // into the human sentence.
                if let detail = ReviewOutcomePresentation.detail(for: outcome) {
                    Text(detail)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .textSelection(.enabled)
                }
            }
            Spacer()
            Button(String(localized: "Dismiss")) { dismiss() }
                .font(.subheadline)
                .accessibilityLabel(String(localized: "Dismiss action outcome"))
        }
        .padding()
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 12))
        .accessibilityElement(children: .contain)
    }

    // Every case is named and colored distinctly — the user never sees
    // a success indicator for a non-success outcome. The banner's display
    // strings live in ReviewOutcomePresentation.swift so they are assertable
    // without rendering a view.
    private var outcomeIcon: String {
        switch outcome {
        case .applied:        "checkmark.circle.fill"
        case .alreadyApplied: "checkmark.circle"
        case .partiallyApplied: "exclamationmark.circle"
        case .conflict:       "exclamationmark.triangle.fill"
        case .staleSession:   "arrow.clockwise.circle.fill"
        case .refused:        "nosign"
        case .failed:         "xmark.circle.fill"
        }
    }

    private var outcomeColor: Color {
        switch outcome {
        case .applied:        .green
        case .alreadyApplied: .blue
        case .partiallyApplied: .orange
        case .conflict:       .orange
        case .staleSession:   .orange
        case .refused:        .red
        case .failed:         .red
        }
    }

}
