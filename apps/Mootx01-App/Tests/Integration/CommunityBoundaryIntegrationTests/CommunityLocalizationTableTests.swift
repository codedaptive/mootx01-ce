// Kept over 150 lines: one suite holding the fixed list of Community localization keys it checks against the shipped table; test files here are split only past 300 lines.
import Foundation
import Testing

// Checks that each dotted localization key in the list below resolves in the shipped
// CommunityApp/en.lproj/Localizable.strings table, so a view never renders the raw key.
// The list is fixed: the test does not read the view sources, so a key added to a view later
// is added here by the author; nothing else checks it.

@Suite("Community localization table")
struct CommunityLocalizationTableTests {
    static let keys: [String] = [
        // CommunityContentView.swift, CommunityContentView+RecallReplyDisclosure.swift
        "recall.empty",
        "recall.failed",
        "recall.reply.title",
        "recall.result.room %@",
        "recall.unstructured",
        // CommunityManagerSetupWindowPresentation.swift
        "manager.setup.action",
        "manager.setup.code.instructions",
        "manager.setup.code.label",
        "manager.setup.dismiss",
        "manager.setup.explanation",
        "manager.setup.opening",
        "manager.setup.refused",
        "manager.setup.section",
        "manager.setup.unavailable",
        // LAN/LANControlView+Policy.swift, +Status.swift, +Controls.swift
        "lan.action.refresh.eligibility",
        "lan.action.refresh.eligibility.a11y",
        "lan.action.start",
        "lan.action.start.a11y",
        "lan.action.start.hint",
        "lan.action.stop",
        "lan.action.stop.a11y",
        "lan.action.stop.hint",
        "lan.auth.expired",
        "lan.auth.not.obtained",
        "lan.auth.valid",
        "lan.outcome.denied %@",
        "lan.outcome.eligibility.failed %@",
        "lan.outcome.eligibility.refused %@",
        "lan.outcome.eligibility.refused.a11y %@",
        "lan.outcome.failed %@",
        "lan.outcome.stop.failed %@",
        "lan.policy.blocked %@",
        "lan.policy.eligible %lld",
        "lan.policy.eligible.a11y %lld",
        "lan.policy.excluded %lld",
        "lan.policy.excluded.a11y %lld",
        "lan.policy.failed %@",
        "lan.policy.loading.a11y",
        "lan.section.policy",
        "lan.section.status",
        "lan.status.active",
        "lan.status.blocked",
        "lan.status.blocked.a11y",
        "lan.status.endpoint.a11y",
        "lan.status.failed",
        "lan.status.interrupted",
        "lan.status.loading.a11y",
        "lan.status.starting",
        "lan.status.stopped",
        // Obsidian/ObsidianSyncView+Authorization.swift, +Status.swift, +StatusContent.swift, +Controls.swift
        "obsidian.action.disable",
        "obsidian.action.disable.a11y",
        "obsidian.action.enable",
        "obsidian.action.enable.a11y",
        "obsidian.action.retry",
        "obsidian.action.retry.a11y",
        "obsidian.action.retry.hint",
        "obsidian.action.select.vault",
        "obsidian.action.select.vault.a11y",
        "obsidian.auth.missing",
        "obsidian.auth.needs.renewal %@",
        "obsidian.auth.valid %@",
        "obsidian.auth.valid.a11y %@",
        "obsidian.outcome.enable.failed %@",
        "obsidian.outcome.enable.refused %@",
        "obsidian.outcome.enable.refused.a11y %@",
        "obsidian.outcome.retry.failed %@",
        "obsidian.outcome.retry.refused %@",
        "obsidian.outcome.retry.refused.a11y %@",
        "obsidian.outcome.vault.denied %@",
        "obsidian.outcome.vault.denied.a11y %@",
        "obsidian.report.disabled.and.removed",
        "obsidian.report.disabled.only",
        "obsidian.section.authorization",
        "obsidian.section.status",
        "obsidian.status.blocked",
        "obsidian.status.blocked.a11y",
        "obsidian.status.checkpoint %lld",
        "obsidian.status.checkpoint.a11y %lld",
        "obsidian.status.failed",
        "obsidian.status.idle",
        "obsidian.status.interrupted",
        "obsidian.status.loading.a11y",
        "obsidian.status.paused",
        "obsidian.status.progress %lld %lld",
        "obsidian.status.scanning",
        "obsidian.status.starting",
        "obsidian.status.synchronizing",
        "obsidian.status.waiting",
        // Recall/CommunityRecallResult.swift
        "recall.result.no.subject",
        // Review/ReviewSessionView.swift, ReviewDuplicatePresentation.swift, ReviewOutcomePresentation*.swift,
        // ReviewSkippedCountPresentation.swift
        "review.completion.failed.a11y %@",
        "review.completion.failed.message",
        "review.completion.failed.title",
        "review.duplicates.count %lld",
        "review.duplicates.record.ids %@",
        "review.duplicates.record.ids.a11y %lld",
        "review.outcome.conflict",
        "review.outcome.detail %@",
        "review.outcome.failed",
        "review.outcome.partially.applied",
        "review.outcome.partially.applied.skipped",
        "review.outcome.partially.skipped %lld",
        "review.outcome.refused",
        "review.skipped.count %lld",
        "review.skipped.count.a11y %lld",
        // Transfer/TransferView.swift and Transfer/TransferView+*.swift
        "transfer.cancel.stage.after.commit",
        "transfer.cancel.stage.after.commit.accessibility",
        "transfer.cancel.stage.before.commit",
        "transfer.cancel.stage.before.commit.accessibility",
        "transfer.cancel.stage.during.commit",
        "transfer.cancel.stage.during.commit.accessibility",
        "transfer.counts.complete.heading",
        "transfer.counts.conflicted.label",
        "transfer.counts.excluded.label",
        "transfer.counts.failed.label",
        "transfer.counts.partial.heading",
        "transfer.counts.receipt.accessibility %@",
        "transfer.counts.receipt.label",
        "transfer.counts.skipped.label",
        "transfer.counts.transferred.label",
        "transfer.export.cancel.button",
        "transfer.export.cancel.button.accessibility",
        "transfer.export.destination.cancelled",
        "transfer.export.destination.denied",
        "transfer.export.destination.heading",
        "transfer.export.destination.none",
        "transfer.export.execute.button",
        "transfer.export.execute.button.accessibility",
        "transfer.export.execute.button.hint.no.plan",
        "transfer.export.job.heading",
        "transfer.export.job.refresh.accessibility",
        "transfer.export.job.refresh.button",
        "transfer.export.plan.button",
        "transfer.export.plan.button.accessibility",
        "transfer.export.plan.heading",
        "transfer.export.scope.cancelled",
        "transfer.export.scope.count %lld",
        "transfer.export.scope.heading",
        "transfer.export.scope.none",
        "transfer.export.select.destination.accessibility",
        "transfer.export.select.destination.button",
        "transfer.export.select.scope.accessibility",
        "transfer.export.select.scope.button",
        "transfer.format.recognized %@",
        "transfer.format.recognized.accessibility %@",
        "transfer.format.unrecognized %@",
        "transfer.format.unrecognized.accessibility %@",
        "transfer.import.cancel.button",
        "transfer.import.cancel.button.accessibility",
        "transfer.import.execute.button",
        "transfer.import.execute.button.accessibility",
        "transfer.import.execute.button.hint.no.plan",
        "transfer.import.job.heading",
        "transfer.import.job.refresh.accessibility",
        "transfer.import.job.refresh.button",
        "transfer.import.plan.button",
        "transfer.import.plan.button.accessibility",
        "transfer.import.plan.button.hint.no.source",
        "transfer.import.plan.heading",
        "transfer.import.plan.refresh.accessibility",
        "transfer.import.plan.refresh.button",
        "transfer.import.select.source.accessibility",
        "transfer.import.select.source.button",
        "transfer.import.source.cancelled",
        "transfer.import.source.denied",
        "transfer.import.source.heading",
        "transfer.import.source.none",
        "transfer.import.source.none.value",
        "transfer.job.progress %lld %lld",
        "transfer.job.progress.accessibility %lld %lld",
        "transfer.job.state.failed",
        "transfer.job.state.failed.partial",
        "transfer.job.state.loading",
        "transfer.job.state.queued",
        "transfer.job.state.refused",
        "transfer.job.state.running",
        "transfer.job.state.waiting",
        "transfer.mode.export.label",
        "transfer.mode.import.label",
        "transfer.mode.picker.accessibility",
        "transfer.mode.picker.label",
        "transfer.outcome.cancel.failed %@",
        "transfer.outcome.cancel.not.found",
        "transfer.outcome.export.execute.denied %@",
        "transfer.outcome.export.execute.denied.a11y %@",
        "transfer.outcome.export.execute.failed %@",
        "transfer.outcome.export.plan.failed %@",
        "transfer.outcome.export.refused %@",
        "transfer.outcome.import.execute.denied %@",
        "transfer.outcome.import.execute.denied.a11y %@",
        "transfer.outcome.import.execute.failed %@",
        "transfer.outcome.import.plan.failed %@",
        "transfer.outcome.job.status.failed %@",
        "transfer.outcome.job.status.not.found",
        "transfer.plan.candidates.label",
        "transfer.plan.conflicts.label",
        "transfer.plan.excluded.label",
        "transfer.plan.execution.refused",
        "transfer.plan.execution.refused.accessibility",
        "transfer.plan.format.label",
        "transfer.plan.format.unrecognized.accessibility",
        "transfer.plan.format.unrecognized.badge",
        "transfer.plan.invalid.label",
        "transfer.root.label",
    ]

    @Test("each Community key resolves in the shipped table", arguments: keys)
    func keyResolves(key: String) throws {
        let table = try communityLocalizationTable()
        #expect(table[key] != nil, "Missing localization key: \(key)")
    }

    /// The English one/other forms each review plural key must expand to.
    static let reviewPluralForms: [String: (one: String, other: String)] = [
        "review.skipped.count %lld": (
            "1 record outside your current unlock is not shown in this review.",
            "%lld records outside your current unlock are not shown in this review."
        ),
        "review.skipped.count.a11y %lld": (
            "1 record is hidden from this review because it is outside your current unlock.",
            "%lld records are hidden from this review because they are outside your current unlock."
        ),
        "review.outcome.partially.skipped %lld": (
            "1 record outside your current unlock was left unchanged.",
            "%lld records outside your current unlock were left unchanged."
        ),
    ]

    @Test("review plural keys defer to the stringsdict count rule")
    func reviewPluralStringsValues() throws {
        let table = try communityLocalizationTable()
        for key in Self.reviewPluralForms.keys {
            #expect(table[key] == "%#@count@", "Plural key does not defer to the stringsdict: \(key)")
        }
    }

    @Test("review plural entries have the exact one and other forms")
    func reviewSkippedCountPluralForms() throws {
        let appRoot = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        let data = try Data(contentsOf: appRoot.appendingPathComponent("CommunityApp/en.lproj/Localizable.stringsdict"))
        let plist = try PropertyListSerialization.propertyList(from: data, options: [], format: nil)
        let table = try #require(plist as? [String: Any])
        for (key, forms) in Self.reviewPluralForms {
            let entry = try #require(table[key] as? [String: Any], "Missing plural entry: \(key)")
            #expect(entry["NSStringLocalizedFormatKey"] as? String == "%#@count@", "Format key: \(key)")
            let rule = try #require(entry["count"] as? [String: Any], "Missing count rule: \(key)")
            #expect(rule["NSStringFormatValueTypeKey"] as? String == "lld", "Value type: \(key)")
            #expect(rule["one"] as? String == forms.one, "one form: \(key)")
            #expect(rule["other"] as? String == forms.other, "other form: \(key)")
        }
    }

    @Test("a partial resolution that kept nothing has its own English sentence")
    func partialAppliedSkippedValue() throws {
        let table = try communityLocalizationTable()
        #expect(table["review.outcome.partially.applied.skipped"]
            == "Resolved in part: some records were left unchanged.")
    }

    @Test("the shipped table contains at least 100 entries")
    func tableIsNotEmpty() throws {
        let table = try communityLocalizationTable()
        #expect(table.count >= 100)
    }

    @Test("a missing key is not present")
    func missingKeyIsAbsent() throws {
        let table = try communityLocalizationTable()
        #expect(table["fixture.missing.localization.key"] == nil)
    }
}
