// codechi:test zit
//! Page sizing and `plan_page`.

use super::*;

#[test]
fn page_rows_follow_the_byte_budget_and_clamp() {
    // 128 floats: 4·128 + 512 = 1024 bytes a row.
    assert_eq!(float_scan_page_rows(128, 256 * 1024), 256);
    // Huge vectors bottom out at the minimum, tiny ones top out at the maximum.
    assert_eq!(float_scan_page_rows(1_000_000, 256 * 1024), FLOAT_SCAN_MIN_PAGE_ROWS);
    assert_eq!(float_scan_page_rows(1, 256 * 1024), 256 * 1024 / 516);
    assert_eq!(float_scan_page_rows(1, 64 * 1024 * 1024), FLOAT_SCAN_MAX_PAGE_ROWS);
    assert_eq!(float_scan_page_rows(usize::MAX, 256 * 1024), FLOAT_SCAN_MIN_PAGE_ROWS);
}

#[test]
fn plan_page_short_page_is_done() {
    let plan = plan_page(&["a", "b", "b"], 4);
    assert_eq!(plan, PagePlan { complete_rows: 3, end: PageEnd::Done });
    assert_eq!(plan_page(&[], 4), PagePlan { complete_rows: 0, end: PageEnd::Done });
}

#[test]
fn plan_page_full_page_drops_the_last_items_rows() {
    let plan = plan_page(&["a", "b", "c", "c"], 4);
    assert_eq!(plan, PagePlan { complete_rows: 2, end: PageEnd::ResumeAtItem });
    // The last item alone is cut, however many rows it has on the page.
    let plan = plan_page(&["a", "a", "b"], 3);
    assert_eq!(plan, PagePlan { complete_rows: 2, end: PageEnd::ResumeAtItem });
}

#[test]
fn plan_page_one_item_filling_the_page_is_read_whole() {
    let plan = plan_page(&["x", "x", "x"], 3);
    assert_eq!(plan, PagePlan { complete_rows: 0, end: PageEnd::ReadItemWhole });
    let plan = plan_page(&["x"], 1);
    assert_eq!(plan, PagePlan { complete_rows: 0, end: PageEnd::ReadItemWhole });
}

#[test]
fn plan_page_compares_items_byte_for_byte() {
    // "é" as one scalar and as e + combining acute are different byte
    // strings; the storage layer orders and matches by bytes, so the
    // planner sees two items. (Swift's String == would call them equal,
    // which its twin of this test guards against.)
    let plan = plan_page(&["\u{e9}", "e\u{301}"], 2);
    assert_eq!(plan, PagePlan { complete_rows: 1, end: PageEnd::ResumeAtItem });
}
