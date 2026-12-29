// codechi:test rit
use super::*;
use super::test_support::{DefaultMetadataStore, NOW};

#[test]
fn trait_default_refuses_named_request() {
    use crate::drawer_store::{CaptureRequest, DrawerStore};
    let store = DefaultMetadataStore::default();
    let mut request = CaptureRequest::new(Drawer::new(Uuid::new_v4().to_string(),
        "default named request", "parent", "actor", NOW, "minilm-v6"));
    request.prior_id = Some(Uuid::new_v4().to_string());
    let expected = LocusKitError::InvalidContent(
        "named predecessor capture is not supported by this DrawerStore impl".into());
    assert_eq!(store.add_drawer_with_metadata(&request, NOW).unwrap_err(), expected);
    let unnamed = CaptureRequest::new(request.drawer.clone());
    assert_eq!(store.insert_capture_batch_with_metadata(&[unnamed, request], NOW).unwrap_err(), expected);
    assert_eq!(store.writes.load(std::sync::atomic::Ordering::SeqCst), 0);
}
