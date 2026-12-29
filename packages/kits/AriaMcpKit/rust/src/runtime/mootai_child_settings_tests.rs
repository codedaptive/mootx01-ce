// codechi:test zit
use crate::test_scratch::ScratchDir;

/// V7. With no mootai beside the test binary, configuring the child from the
/// settings installs nothing and does not panic. This test installs no child
/// itself: the child seam is process-wide, and other tests load through the
/// process manager, which reads it.
#[test]
fn v7_configure_mootai_child_without_a_mootai_beside_the_binary_leaves_no_child() {
    let config = ScratchDir::new("aria-mootai-config");
    std::fs::create_dir_all(config.path()).unwrap();
    super::configure_mootai_child_from_settings(Some(config.path()));
    assert!(
        crate::process_model_runtime::mootai_child().is_none(),
        "no mootai executable beside the test binary means no child"
    );
}
