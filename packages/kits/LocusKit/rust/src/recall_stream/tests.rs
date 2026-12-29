// codechi:test zit
use super::*;
use crate::drawer::Drawer;
use crate::filter::HydrationLevel;

fn make_drawer(id: &str, content: &str) -> Drawer {
    Drawer::new(
        id,
        content,
        "test-parent",
        "alice",
        1_700_000_000,
        "test-v1",
    )
}

// --- Default page size ---

#[test]
fn default_page_size_is_fifty() {
    assert_eq!(RecallStream::DEFAULT_PAGE_SIZE, 50);
}

// --- Empty corpus ---

#[test]
fn empty_corpus_emits_one_final_page() {
    let mut stream = RecallStream::new(vec![], 50, HydrationLevel::Structured);
    let page = stream.next_page().expect("should emit one page");
    assert!(page.rows.is_empty());
    assert_eq!(page.page_index, 0);
    assert!(page.is_last);
    assert!(stream.next_page().is_none(), "no pages after last");
}

// --- Single page ---

#[test]
fn three_rows_one_page_when_page_size_ten() {
    let rows = vec![
        make_drawer("d1", "a"),
        make_drawer("d2", "b"),
        make_drawer("d3", "c"),
    ];
    let mut stream = RecallStream::new(rows, 10, HydrationLevel::Structured);
    let page = stream.next_page().unwrap();
    assert_eq!(page.rows.len(), 3);
    assert_eq!(page.page_index, 0);
    assert!(page.is_last);
    assert!(stream.next_page().is_none());
}

// --- Pagination ---

#[test]
fn five_rows_page_size_two_gives_three_pages() {
    let rows: Vec<_> = (1..=5)
        .map(|i| make_drawer(&format!("d{i}"), &format!("c{i}")))
        .collect();
    let mut stream = RecallStream::new(rows, 2, HydrationLevel::Structured);

    let p0 = stream.next_page().unwrap();
    assert_eq!(p0.rows.len(), 2);
    assert_eq!(p0.page_index, 0);
    assert!(!p0.is_last);

    let p1 = stream.next_page().unwrap();
    assert_eq!(p1.rows.len(), 2);
    assert_eq!(p1.page_index, 1);
    assert!(!p1.is_last);

    let p2 = stream.next_page().unwrap();
    assert_eq!(p2.rows.len(), 1);
    assert_eq!(p2.page_index, 2);
    assert!(p2.is_last);

    assert!(stream.next_page().is_none());
}

// --- page_size clamped to 1 ---

#[test]
fn zero_page_size_clamped_to_one() {
    // page_size = 0 must be clamped to 1, not produce an infinite loop.
    let rows = vec![make_drawer("d1", "x"), make_drawer("d2", "y")];
    let mut stream = RecallStream::new(rows, 0, HydrationLevel::Structured);
    let p0 = stream.next_page().unwrap();
    assert_eq!(p0.rows.len(), 1);
    assert!(!p0.is_last);
    let p1 = stream.next_page().unwrap();
    assert_eq!(p1.rows.len(), 1);
    assert!(p1.is_last);
    assert!(stream.next_page().is_none());
}

// --- BitmapOnly hydration ---

#[test]
fn bitmap_only_strips_content() {
    let mut d = make_drawer("d1", "secret content");
    d.adjective_bitmap = 0xF0; // preserve bitmap value
    let rows = vec![d.clone()];
    let mut stream = RecallStream::new(rows, 50, HydrationLevel::BitmapOnly);
    let page = stream.next_page().unwrap();
    assert_eq!(page.rows.len(), 1);
    // content cleared
    assert_eq!(page.rows[0].content, "");
    // bitmap preserved
    assert_eq!(page.rows[0].adjective_bitmap, 0xF0);
    // id preserved
    assert_eq!(page.rows[0].id, "d1");
}

// --- Structured hydration passes through ---

#[test]
fn structured_hydration_preserves_content() {
    let rows = vec![make_drawer("d1", "keep me")];
    let mut stream = RecallStream::new(rows, 50, HydrationLevel::Structured);
    let page = stream.next_page().unwrap();
    assert_eq!(page.rows[0].content, "keep me");
}

// --- collect_all ---

#[test]
fn collect_all_drains_all_rows() {
    let rows: Vec<_> = (1..=7)
        .map(|i| make_drawer(&format!("d{i}"), "x"))
        .collect();
    let stream = RecallStream::new(rows, 3, HydrationLevel::Structured);
    let all = stream.collect_all();
    assert_eq!(all.len(), 7);
}
