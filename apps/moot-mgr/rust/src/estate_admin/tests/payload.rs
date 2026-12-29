// codechi:test rit
// `EstateAdmin::payload`: the hosted rows, sorted by UUID, with the default mount state.

use genius_locus_kit::EstateKind;

use super::support::scratch_estates_dir;
use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::EstateAdmin;

#[test]
fn payload_reflects_hosted_estate_sorted() {
    let estates_dir = scratch_estates_dir();
    let mut admin = EstateAdmin::new(estates_dir.clone(), format!("{estates_dir}.identity"));
    admin.host_row_for_test("E1", EstateKind::Glk, EstateBackendKind::InMemory, None);
    admin.host_row_for_test("E2", EstateKind::CorpusOnly, EstateBackendKind::InMemory, None);
    let payload = admin.payload();
    assert_eq!(payload.hosted.len(), 2);
    // Sorted by UUID for byte-stable output.
    assert!(payload.hosted[0].estate_uuid <= payload.hosted[1].estate_uuid);
    // Mount-state badge defaults to "mounted" for a hosted row with no open estate.
    assert!(payload.hosted.iter().all(|e| e.mount_state == "mounted"));
}
