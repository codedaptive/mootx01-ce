// Swift twin: EnqueueMissingDrawersHeldGateTests.swift.
use std::collections::HashSet;

use crate::encode_intake_support::{capture_frame, provision_glk_estate, NOW};

#[test]
fn enqueues_on_live_frontier_without_draining_while_gate_is_held() {
    let (mut coord, handle) = provision_glk_estate();
    let corpus = coord.corpus_for(&handle).unwrap();
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    let drawer = coord.capture_batch(&handle, vec![capture_frame("held gate missing drawer")], NOW).unwrap().remove(0);
    let ids: HashSet<String> = [drawer.id.clone()].into_iter().collect();
    assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap().enqueued, 1);
    assert!(corpus.live_encode_content_ids().unwrap().contains(&drawer.id));
}
