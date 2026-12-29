import AriaMCPWire
import ServingLib

extension AriaV2DataMobilityConfirmation {
    /// `moot_reclassify_fdc`: the versions, counts, floor stamp and change list
    /// the server computed. `applied` repeats the call's `apply`, `estate_id` is
    /// launch context, and `mode` stays only when the call omitted it (the
    /// server's default). The text is the report's lines without the estate line
    /// or the call's limit, and names the mode only when the server chose it:
    /// the `mode:` line and the `note:` line's `mode=<mode>` appear only when
    /// the call omitted `mode`.
    /// The learned scorer (`mode: scorer`, always sent) keeps its one-line text.
    /// On a scorer apply each `changes` row keeps `id` (the join key) and drops
    /// `result_id` and `source_revision_digest`, which repeat the call's
    /// selections; a dry run keeps both, since the caller needs them to apply.
    static func reclassify(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        var report = server.objectValue ?? [:]
        let modeOmitted = arguments.objectValue?["mode"] == nil
        let dropped: Set<String> = modeOmitted ? ["applied", "estate_id"] : ["applied", "estate_id", "mode"]
        if report["mode"] == .string("scorer"), arguments.objectValue?["apply"] == .bool(true),
           let changes = report["changes"]?.arrayValue {
            report["changes"] = .array(changes.map { row in
                .object((row.objectValue ?? [:]).filter { $0.key != "result_id" && $0.key != "source_revision_digest" })
            })
        }
        let data = JSONValue.object(report.filter { !dropped.contains($0.key) })
        guard report["mode"] != .string("scorer") else {
            return .init(data: data, text: "Learned FDC suggestions: \(count(report, "candidates")); applied: \(count(report, "updated")).")
        }
        return .init(data: data, text: reclassifyLines(report, modeOmitted: modeOmitted).joined(separator: "\n"))
    }

    private static func reclassifyLines(_ report: [String: JSONValue], modeOmitted: Bool) -> [String] {
        let applied = report["applied"] == .bool(true)
        let mode = report["mode"]?.stringValue ?? ""
        let skipped = count(report, "skipped_non_candidate_changes")
        func text(_ key: String) -> String { report[key]?.stringValue ?? "none" }
        var lines = ["fdc_reclassify complete."]
        if modeOmitted { lines.append("mode: \(mode)") }
        lines += [
            "fdc_data_version: \(text("fdc_data_version"))",
            "fdc_recalculation_version: \(text("fdc_recalculation_version"))",
            "estate_recalced_data_version_before: \(text("estate_recalced_data_version_before"))",
            "scanned: \(count(report, "scanned")) active drawer(s)",
            "unchanged: \(count(report, "unchanged"))",
            "empty_content: \(count(report, "empty_content"))",
            "candidates: \(count(report, "candidates"))",
            applied ? "updated: \(count(report, "updated"))" : "would_update: \(count(report, "would_update"))",
            "unclassified_after: \(count(report, "unclassified_after"))",
            "skipped_non_candidate_changes: \(skipped)",
            "estate_recalced_data_version_after: \(text("estate_recalced_data_version_after"))",
            "floor_stamp: \(text("floor_stamp"))",
        ]
        if !applied { lines.append("dry_run: pass apply=true to write candidate anchor changes") }
        if mode != "all" && skipped > 0 {
            let left = modeOmitted ? "mode=\(mode) left \(skipped) changed non-suspect anchor(s) untouched" : "\(skipped) changed non-suspect anchor(s) left untouched"
            lines.append("note: \(left); rerun with mode=all to reset every changed active drawer from content")
        }
        return lines + changeLines(report)
    }

    /// The listed changes, one per line, and how many more there are.
    private static func changeLines(_ report: [String: JSONValue]) -> [String] {
        let changes = (report["changes"]?.arrayValue ?? []).compactMap(\.objectValue)
        guard !changes.isEmpty else { return [] }
        let omitted = count(report, "changes_omitted")
        return ["changes:"]
            + changes.map { "  \($0["id"]?.stringValue ?? ""): \(anchor($0, "old")) -> \(anchor($0, "new"))" }
            + (omitted > 0 ? ["  ... \(omitted) more"] : [])
    }

    /// `code [qid]`, or the code alone when the change names no QID.
    private static func anchor(_ change: [String: JSONValue], _ side: String) -> String {
        let code = change["\(side)_code"]?.stringValue ?? ""
        guard let qid = change["\(side)_qid"]?.stringValue else { return code }
        return "\(code) [\(qid)]"
    }

    private static func count(_ report: [String: JSONValue], _ key: String) -> Int64 {
        report[key]?.integerValue ?? 0
    }
}
