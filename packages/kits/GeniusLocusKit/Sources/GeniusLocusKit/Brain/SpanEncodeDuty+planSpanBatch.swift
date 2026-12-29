import CorpusKit

extension SpanEncodeDuty {

    /// The planning step of `_encodeBatch`: every drawer's span plan, its
    /// texts laid end to end in drawer order (`allTexts`) and its range in
    /// that list. A drawer with empty content, or whose content yields no
    /// span, has no plan and is counted in `skipped`.
    static func planSpanBatch(
        _ pending: [SpanDrawerItem],
        spec: EncoderModelSpec
    ) -> (plans: [SpanBatchPlan], allTexts: [String], skipped: Int) {
        var plans: [SpanBatchPlan] = []
        var allTexts: [String] = []
        var skipped = 0
        for item in pending {
            guard !item.content.isEmpty, let plan = spanPlan(content: item.content, spec: spec) else {
                skipped += 1
                continue
            }
            let start = allTexts.count
            allTexts.append(contentsOf: plan.texts)
            plans.append((item, plan.bounds, start..<allTexts.count))
        }
        return (plans, allTexts, skipped)
    }
}
