// codechi:test zit
// One behaviour's tests (result ordering); 282 lines, stays whole under the small-files 300-line test rule.
use super::super::*;
use super::support::*;

// -----------------------------------------------------------------
// Ordering
// -----------------------------------------------------------------

#[test]
fn order_by_event_time_desc() {
    let store = make_store();
    let mut early = base_drawer("early");
    early.event_time = NOW + 1;
    let mut late = base_drawer("late");
    late.event_time = NOW + 100;
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let result =
        BitmapEvaluator::evaluate(&frame, &[early.clone(), late.clone()], store.as_ref(), &BTreeMap::new())
            .unwrap();
    assert_eq!(result[0].id, "late");
    assert_eq!(result[1].id, "early");
}

#[test]
fn order_by_event_time_asc() {
    let store = make_store();
    let mut early = base_drawer("early");
    early.event_time = NOW + 1;
    let mut late = base_drawer("late");
    late.event_time = NOW + 100;
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeAsc,
        as_of: None,
        trace_limit: None,
    };
    let result = BitmapEvaluator::evaluate(&frame, &[late, early], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result[0].id, "early");
    assert_eq!(result[1].id, "late");
}

#[test]
fn order_by_room_asc() {
    let store = make_store();
    // room resolved from node_names map, not drawer fields.
    // Give each drawer a distinct parent_node_id so they map to different rooms.
    let mut k = base_drawer("k");
    k.parent_node_id = "parent-k".to_string();
    let mut s = base_drawer("s");
    s.parent_node_id = "parent-s".to_string();
    let mut node_names = BTreeMap::new();
    node_names.insert("parent-k".to_string(), ("wing".to_string(), "kitchen".to_string()));
    node_names.insert("parent-s".to_string(), ("wing".to_string(), "den".to_string()));
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByRoomAsc,
        as_of: None,
        trace_limit: None,
    };
    let result = BitmapEvaluator::evaluate(&frame, &[k, s], store.as_ref(), &node_names).unwrap();
    // Verify ordering: "den" < "kitchen" lexicographically.
    assert_eq!(result[0].id, "s");
    assert_eq!(result[1].id, "k");
}

// -----------------------------------------------------------------
// Event-time ordering uses (event_time, content, id), with every key in
// the requested direction. Room ordering uses (room name, id) ascending.
// Text keys compare by UTF-8 bytes.
// -----------------------------------------------------------------

#[test]
fn order_by_event_time_desc_tiebreak_by_content_then_id() {
    let store = make_store();
    let mut alpha = base_drawer("z-id");
    alpha.content = "alpha".to_string();
    alpha.event_time = NOW + 50;
    let mut beta_a = base_drawer("a-id");
    beta_a.content = "beta".to_string();
    beta_a.event_time = NOW + 50;
    let mut beta_b = base_drawer("b-id");
    beta_b.content = "beta".to_string();
    beta_b.event_time = NOW + 50;
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    // Content desc precedes id desc, regardless of input order.
    for input in [
        vec![alpha.clone(), beta_a.clone(), beta_b.clone()],
        vec![beta_b.clone(), beta_a.clone(), alpha.clone()],
    ] {
        let result = BitmapEvaluator::evaluate(&frame, &input, store.as_ref(), &BTreeMap::new()).unwrap();
        assert_eq!(result.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["b-id", "a-id", "z-id"]);
    }
}

#[test]
fn order_by_event_time_asc_tiebreak_by_content_then_id() {
    let store = make_store();
    let mut alpha = base_drawer("z-id");
    alpha.content = "alpha".to_string();
    alpha.event_time = NOW + 50;
    let mut beta_a = base_drawer("a-id");
    beta_a.content = "beta".to_string();
    beta_a.event_time = NOW + 50;
    let mut beta_b = base_drawer("b-id");
    beta_b.content = "beta".to_string();
    beta_b.event_time = NOW + 50;
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeAsc,
        as_of: None,
        trace_limit: None,
    };
    for input in [
        vec![alpha.clone(), beta_a.clone(), beta_b.clone()],
        vec![beta_b.clone(), beta_a.clone(), alpha.clone()],
    ] {
        let result = BitmapEvaluator::evaluate(&frame, &input, store.as_ref(), &BTreeMap::new()).unwrap();
        assert_eq!(result.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["z-id", "a-id", "b-id"]);
    }
}

#[test]
fn event_time_desc_is_reverse_of_asc() {
    let store = make_store();
    let mut early = base_drawer("early-id");
    early.content = "beta".to_string();
    early.event_time = NOW + 10;
    let mut alpha = base_drawer("z-id");
    alpha.content = "alpha".to_string();
    alpha.event_time = NOW + 50;
    let mut beta_a = base_drawer("a-id");
    beta_a.content = "beta".to_string();
    beta_a.event_time = NOW + 50;
    let mut beta_b = base_drawer("b-id");
    beta_b.content = "beta".to_string();
    beta_b.event_time = NOW + 50;
    let mut late = base_drawer("late-id");
    late.content = "alpha".to_string();
    late.event_time = NOW + 100;
    let input = [beta_a, late, alpha, early, beta_b];
    let mut frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeAsc,
        as_of: None,
        trace_limit: None,
    };
    let asc = BitmapEvaluator::evaluate(&frame, &input, store.as_ref(), &BTreeMap::new()).unwrap();
    frame.ordering = Ordering::ByEventTimeDesc;
    let desc = BitmapEvaluator::evaluate(&frame, &input, store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(
        desc.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(),
        asc.iter().rev().map(|d| d.id.as_str()).collect::<Vec<_>>()
    );
}

#[test]
fn content_tiebreak_compares_utf8_bytes() {
    let store = make_store();
    let mut decomposed = base_drawer("z-id");
    decomposed.content = "e\u{301}".to_string();
    decomposed.event_time = NOW + 50;
    let mut f = base_drawer("b-id");
    f.content = "f".to_string();
    f.event_time = NOW + 50;
    let mut composed = base_drawer("a-id");
    composed.content = "\u{e9}".to_string();
    composed.event_time = NOW + 50;
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeAsc,
        as_of: None,
        trace_limit: None,
    };
    let result = BitmapEvaluator::evaluate(&frame, &[composed, f, decomposed], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.iter().map(|d| d.content.as_str()).collect::<Vec<_>>(), ["e\u{301}", "f", "\u{e9}"]);
}

#[test]
fn room_order_compares_utf8_bytes() {
    let store = make_store();
    let mut decomposed = base_drawer("z-id");
    decomposed.parent_node_id = "parent-decomposed".to_string();
    let mut f = base_drawer("b-id");
    f.parent_node_id = "parent-f".to_string();
    let mut composed = base_drawer("a-id");
    composed.parent_node_id = "parent-composed".to_string();
    let mut node_names = BTreeMap::new();
    node_names.insert(decomposed.parent_node_id.clone(), ("wing".to_string(), "e\u{301}".to_string()));
    node_names.insert(f.parent_node_id.clone(), ("wing".to_string(), "f".to_string()));
    node_names.insert(composed.parent_node_id.clone(), ("wing".to_string(), "\u{e9}".to_string()));
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByRoomAsc,
        as_of: None,
        trace_limit: None,
    };
    let result = BitmapEvaluator::evaluate(&frame, &[composed, f, decomposed], store.as_ref(), &node_names).unwrap();
    assert_eq!(
        result.iter().map(|d| node_names[&d.parent_node_id].1.as_str()).collect::<Vec<_>>(),
        ["e\u{301}", "f", "\u{e9}"]
    );
}

#[test]
fn order_by_event_time_asc_tiebreak_by_id() {
    let store = make_store();
    let mut d_z = base_drawer("z-id");
    d_z.event_time = NOW + 50;
    let mut d_a = base_drawer("a-id");
    d_a.event_time = NOW + 50;
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByEventTimeAsc,
        as_of: None,
        trace_limit: None,
    };
    let result_fwd =
        BitmapEvaluator::evaluate(&frame, &[d_z.clone(), d_a.clone()], store.as_ref(), &BTreeMap::new())
            .unwrap();
    let result_rev =
        BitmapEvaluator::evaluate(&frame, &[d_a.clone(), d_z.clone()], store.as_ref(), &BTreeMap::new())
            .unwrap();
    assert_eq!(result_fwd[0].id, "a-id", "tie-break asc: smaller id first (fwd)");
    assert_eq!(result_rev[0].id, "a-id", "tie-break asc: smaller id first (rev)");
}

#[test]
fn order_by_room_asc_tiebreak_by_id() {
    let store = make_store();
    // Two drawers in the same room — "a-id" < "z-id".
    // room resolved from node_names map, not drawer.room field.
    let d_z = base_drawer("z-id");
    let d_a = base_drawer("a-id");
    // Both drawers share the same parent_node_id (from base_drawer),
    // so they sort to the same room name — tie-break by id applies.
    let mut node_names = BTreeMap::new();
    node_names.insert(d_z.parent_node_id.clone(), ("wing".to_string(), "kitchen".to_string()));
    let frame = RecallFrame {
        filter_chain: vec![],
        hydration_level: crate::filter::HydrationLevel::Structured,
        limit: None,
        ordering: Ordering::ByRoomAsc,
        as_of: None,
        trace_limit: None,
    };
    let result_fwd =
        BitmapEvaluator::evaluate(&frame, &[d_z.clone(), d_a.clone()], store.as_ref(), &node_names)
            .unwrap();
    let result_rev =
        BitmapEvaluator::evaluate(&frame, &[d_a.clone(), d_z.clone()], store.as_ref(), &node_names)
            .unwrap();
    assert_eq!(result_fwd[0].id, "a-id", "tie-break room: smaller id first (fwd)");
    assert_eq!(result_rev[0].id, "a-id", "tie-break room: smaller id first (rev)");
}
