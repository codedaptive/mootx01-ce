// codechi:test rit
//! `field_lww_merge` per-column outcomes: disjoint, newest, stale, tie, commutativity, row-grain fallback.
//! Past 150 lines: the tests of one behaviour, `field_lww_merge`'s per-column outcome, under the 300-line limit for test files.

use super::*;
use super::support::*;

// ── field_lww_merge ──────────────────────────────────────────────────────

/// Disjoint columns: each replica contributes a column the other lacks.
/// After merge, both columns survive in the result (and both appear in
/// updated_column_hlcs).
#[test]
fn merge_disjoint_columns_both_survive() {
    // Incoming record has column "title" at T=200.
    let mut incoming_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    incoming_values.insert("title".to_string(), TypedValue::Text("Hello".to_string()));
    let incoming_col_hlcs = col_map(&[("title", hlc(200, 0, 1))]);

    // Local has column "body" at T=100 (different column, no conflict).
    let local_col_hlcs = col_map(&[("body", hlc(100, 0, 1))]);

    let (apply, updated) = field_lww_merge(
        incoming_values,
        Some(&incoming_col_hlcs),
        hlc(200, 0, 1),
        &local_col_hlcs,
    );

    // "title" must be applied (no local HLC → first write wins).
    assert_eq!(
        apply.get("title"),
        Some(&TypedValue::Text("Hello".to_string())),
        "incoming disjoint column must be applied"
    );
    // "body" is not in incoming_values, so it's untouched.
    assert!(!apply.contains_key("body"), "local-only column must not appear in apply set");

    // updated_column_hlcs must contain both: "title" at T=200, "body" retained at T=100.
    assert_eq!(updated.entries.get("title"), Some(&hlc(200, 0, 1)));
    assert_eq!(updated.entries.get("body"),  Some(&hlc(100, 0, 1)));
}

/// Same column, newest HLC wins — incoming T=200 beats local T=100.
#[test]
fn merge_same_column_newest_wins() {
    let mut incoming: BTreeMap<String, TypedValue> = BTreeMap::new();
    incoming.insert("title".to_string(), TypedValue::Text("Newer".to_string()));
    let incoming_col_hlcs = col_map(&[("title", hlc(200, 0, 1))]);

    let local_col_hlcs = col_map(&[("title", hlc(100, 0, 1))]);

    let (apply, updated) = field_lww_merge(
        incoming,
        Some(&incoming_col_hlcs),
        hlc(200, 0, 1),
        &local_col_hlcs,
    );

    // Incoming wins (T=200 > T=100).
    assert_eq!(
        apply.get("title"),
        Some(&TypedValue::Text("Newer".to_string())),
        "incoming column with higher HLC must win"
    );
    assert_eq!(updated.entries.get("title"), Some(&hlc(200, 0, 1)));
}

/// Same column, stale incoming (T=50 < local T=100) — local wins, column NOT applied.
#[test]
fn merge_same_column_stale_incoming_loses() {
    let mut incoming: BTreeMap<String, TypedValue> = BTreeMap::new();
    incoming.insert("title".to_string(), TypedValue::Text("Stale".to_string()));
    let incoming_col_hlcs = col_map(&[("title", hlc(50, 0, 1))]);

    let local_col_hlcs = col_map(&[("title", hlc(100, 0, 1))]);

    let (apply, updated) = field_lww_merge(
        incoming,
        Some(&incoming_col_hlcs),
        hlc(50, 0, 1),
        &local_col_hlcs,
    );

    // Stale incoming must not overwrite local.
    assert!(apply.is_empty(), "stale incoming column must not be applied");
    // Local HLC must be unchanged.
    assert_eq!(updated.entries.get("title"), Some(&hlc(100, 0, 1)));
}

/// Tie (equal HLCs) — incoming wins (>= semantics, not >).
/// Equal-HLC ties resolve to incoming to guarantee eventual convergence.
#[test]
fn merge_tie_incoming_wins() {
    let mut incoming: BTreeMap<String, TypedValue> = BTreeMap::new();
    incoming.insert("title".to_string(), TypedValue::Text("Tie-wins".to_string()));
    let tie_hlc = hlc(100, 0, 1);
    let incoming_col_hlcs = col_map(&[("title", tie_hlc)]);
    let local_col_hlcs   = col_map(&[("title", tie_hlc)]);

    let (apply, _) = field_lww_merge(
        incoming,
        Some(&incoming_col_hlcs),
        tie_hlc,
        &local_col_hlcs,
    );

    // Tie → incoming wins (>= semantics).
    assert!(apply.contains_key("title"), "tie must resolve to incoming (>= semantics)");
}

/// Commutativity property: merge(A over B) and merge(B over A) must agree
/// on which value each column holds when the HLCs differ.
#[test]
fn merge_commutativity_property() {
    // A has "title" at T=200, "body" at T=50.
    let mut a_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    a_values.insert("title".to_string(), TypedValue::Text("A-title".to_string()));
    a_values.insert("body".to_string(),  TypedValue::Text("A-body".to_string()));
    let a_col_hlcs = col_map(&[("title", hlc(200, 0, 1)), ("body", hlc(50, 0, 1))]);

    // B has "title" at T=100, "body" at T=300.
    let mut b_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    b_values.insert("title".to_string(), TypedValue::Text("B-title".to_string()));
    b_values.insert("body".to_string(),  TypedValue::Text("B-body".to_string()));
    let b_col_hlcs = col_map(&[("title", hlc(100, 0, 1)), ("body", hlc(300, 0, 1))]);

    // Order 1: start with A's state, apply B on top.
    let (apply_b_over_a, final_b_over_a) = field_lww_merge(
        b_values.clone(),
        Some(&b_col_hlcs),
        hlc(300, 0, 1),
        &a_col_hlcs,
    );
    // Now take A as winner where A won, fold in B's apply set.
    // Build state_after_b_over_a: start with A's values, overwrite with apply set.
    let mut state_b_over_a: BTreeMap<String, String> = BTreeMap::new();
    state_b_over_a.insert("title".to_string(), "A-title".to_string()); // A wins title
    state_b_over_a.insert("body".to_string(),  "A-body".to_string());  // A initial
    for (k, v) in &apply_b_over_a {
        if let TypedValue::Text(s) = v {
            state_b_over_a.insert(k.clone(), s.clone());
        }
    }

    // Order 2: start with B's state, apply A on top.
    let (apply_a_over_b, final_a_over_b) = field_lww_merge(
        a_values.clone(),
        Some(&a_col_hlcs),
        hlc(200, 0, 1),
        &b_col_hlcs,
    );
    let mut state_a_over_b: BTreeMap<String, String> = BTreeMap::new();
    state_a_over_b.insert("title".to_string(), "B-title".to_string()); // B initial
    state_a_over_b.insert("body".to_string(),  "B-body".to_string());  // B wins body
    for (k, v) in &apply_a_over_b {
        if let TypedValue::Text(s) = v {
            state_a_over_b.insert(k.clone(), s.clone());
        }
    }

    // Both orderings must converge on the same per-column winner:
    //   title: A wins (T=200 > T=100)
    //   body:  B wins (T=300 > T=50)
    assert_eq!(state_b_over_a["title"], "A-title", "title: A must win (T=200 > T=100)");
    assert_eq!(state_b_over_a["body"],  "B-body",  "body: B must win (T=300 > T=50)");
    assert_eq!(state_a_over_b["title"], "A-title", "commutativity: title must be same");
    assert_eq!(state_a_over_b["body"],  "B-body",  "commutativity: body must be same");

    // HLC maps must also converge.
    assert_eq!(final_b_over_a.entries["title"], hlc(200, 0, 1));
    assert_eq!(final_b_over_a.entries["body"],  hlc(300, 0, 1));
    assert_eq!(final_b_over_a, final_a_over_b, "updated HLC maps must be identical");
}

/// Fallback to row-grain HLC when incoming_column_hlcs is omitted
/// (backward-compat: sender does not carry per-column HLCs).
#[test]
fn merge_row_grain_fallback_when_no_column_hlcs() {
    let mut incoming: BTreeMap<String, TypedValue> = BTreeMap::new();
    incoming.insert("note".to_string(), TypedValue::Text("from old sender".to_string()));

    // Incoming omits column HLCs — use row-grain HLC as fallback.
    let row_hlc = hlc(500, 0, 1);

    // Local column HLC is older (T=100 < T=500) — incoming wins.
    let local_col_hlcs = col_map(&[("note", hlc(100, 0, 1))]);

    let (apply, _) = field_lww_merge(
        incoming,
        None,
        row_hlc,
        &local_col_hlcs,
    );
    assert!(apply.contains_key("note"), "row-grain fallback must allow win when row HLC is newer");

    // Now test stale row-grain fallback: row HLC older than local column.
    let mut incoming2: BTreeMap<String, TypedValue> = BTreeMap::new();
    incoming2.insert("note".to_string(), TypedValue::Text("stale old sender".to_string()));
    let (apply2, _) = field_lww_merge(
        incoming2,
        None,
        hlc(50, 0, 1),  // row HLC older than local column T=100
        &local_col_hlcs,
    );
    assert!(apply2.is_empty(), "stale row-grain fallback must not overwrite newer local column");
}
