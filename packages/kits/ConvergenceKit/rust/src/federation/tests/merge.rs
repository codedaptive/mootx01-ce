// codechi:test zit
//! `field_lww_merge` over present, empty and omitted column-HLC maps.

use super::*;
use super::support::*;

#[test]
fn merge_unmapped_column_with_local_hlc_not_applied() {
    let local = col_map(&[("title", hlc(100, 0, 1))]);
    let incoming = col_map(&[("body", hlc(300, 0, 1))]);
    let (applied, updated) = field_lww_merge(merge_value(), Some(&incoming), hlc(300, 0, 1), &local);
    assert!(applied.is_empty());
    assert_eq!(updated, local);
}

#[test]
fn merge_mapped_column_applies_iff_newer_or_equal() {
    let local = col_map(&[("title", hlc(100, 0, 1))]);
    for (time, expected) in [(101, true), (100, true), (99, false)] {
        let incoming = col_map(&[("title", hlc(time, 0, 1))]);
        let (applied, updated) = field_lww_merge(merge_value(), Some(&incoming), hlc(300, 0, 1), &local);
        assert_eq!(applied.contains_key("title"), expected);
        assert_eq!(updated.entries["title"], hlc(if expected { time } else { 100 }, 0, 1));
    }
}

#[test]
fn merge_unmapped_column_without_local_hlc_applied_and_unstamped() {
    let (applied, updated) = field_lww_merge(merge_value(), Some(&ColumnHLCMap::default()), hlc(300, 0, 1), &ColumnHLCMap::default());
    assert_eq!(applied, merge_value());
    assert!(updated.entries.is_empty());
}

#[test]
fn merge_present_empty_map_applies_no_stamped_column() {
    let local = col_map(&[("title", hlc(100, 0, 1))]);
    let (applied, updated) = field_lww_merge(merge_value(), Some(&ColumnHLCMap::default()), hlc(300, 0, 1), &local);
    assert!(applied.is_empty());
    assert_eq!(updated, local);
}

#[test]
fn merge_omitted_map_is_row_grain() {
    let local = col_map(&[("title", hlc(100, 0, 1))]);
    let (applied, updated) = field_lww_merge(merge_value(), None, hlc(300, 0, 1), &local);
    assert_eq!(applied, merge_value());
    assert_eq!(updated.entries["title"], hlc(300, 0, 1));
    let (stale, updated) = field_lww_merge(merge_value(), None, hlc(50, 0, 1), &local);
    assert!(stale.is_empty());
    assert_eq!(updated, local);
}
