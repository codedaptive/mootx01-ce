use locus_kit::recall_trace_item::RecallTraceItem;

pub(crate) fn make_trace(id: &str, target: &str, recalled_at_iso: &str, used: bool) -> RecallTraceItem {
    RecallTraceItem::new(
        id,
        target,
        recalled_at_iso,
        None,
        if used { RecallTraceItem::FLAG_USED } else { 0 },
    )
}

pub(crate) fn ts(offset_secs: u32) -> String {
    let base_secs = 22 * 3600 + 13 * 60 + 20;
    let total_secs = base_secs + offset_secs;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("2023-11-14T{h:02}:{m:02}:{s:02}Z")
}

pub(crate) fn max_preference_rooms_plus_one_vector() -> Vec<RecallTraceItem> {
    let mut traces: Vec<RecallTraceItem> = (0_u32..201)
        .map(|i| make_trace(&format!("dis-{i}"), &format!("drawer-{i:03}"), &ts(i), false))
        .collect();
    traces.push(make_trace("end-200", "drawer-200", &ts(201), true));
    assert_eq!(traces.len(), 202);
    traces
}
