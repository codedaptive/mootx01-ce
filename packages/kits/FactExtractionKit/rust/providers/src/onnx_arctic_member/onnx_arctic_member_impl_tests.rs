// codechi:test rit
use super::OnnxArcticMember;
use model_runtime_kit::RuntimeFailure;

#[test]
fn load_refuses_a_folder_without_a_member_as_asset_mismatch() {
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(OnnxArcticMember::load(directory.path()).err(), Some(RuntimeFailure::AssetMismatch));
}
