// codechi:test zit
// A stale handle (closed, or never opened) is refused by the paged fact-pass steps and by the
// deferral's begin and end before any read or write. Twin of Swift
// `FactVectorLifecycleTests+StaleHandle.swift`.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::GeniusLocusKitError;

use super::support::{provision, NOW};

/// Twin of Swift `staleHandleDeferralBeginAndEndRefuse` (Swift has no page verbs: its rows are
/// begin and end only).
#[test]
fn stale_handle_deferral_and_page_verbs_refuse() {
    let verbs = ["prepare", "sweep_page", "encode_page", "begin", "end"];
    let mut failures = Vec::new();
    for state in ["closed", "never opened"] {
        for verb in verbs {
            let (mut coord, h, _, _) = provision();
            coord.close(&h).unwrap();
            let handle = if state == "closed" { h } else { EstateHandle::new([7; 16], 0, 100).unwrap() };
            let got = match verb {
                "prepare" => coord.prepare_fact_vector_pass(&handle),
                "sweep_page" => coord.sweep_retired_fact_vector_page(&handle, None).map(|_| ()),
                "encode_page" => coord.encode_owed_fact_vector_page(&handle, None, NOW).map(|_| ()),
                "begin" => coord.begin_deferred_fact_vectors(&handle),
                "end" => coord.end_deferred_fact_vectors(&handle, NOW).map(|_| ()),
                _ => unreachable!(),
            };
            if got != Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid }) {
                failures.push(format!("{state}, {verb}: got {got:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
