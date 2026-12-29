// codechi:test zut
use super::ResidentStepLayout;
use crate::RuntimeFailure;

#[test]
fn resident_step_layout_new() {
    let layout = ResidentStepLayout::new(
        vec!["cache_k".into(), "cache_v".into()], vec![2, 1, 2, 8, 4],
        "float16".into(), Some(3),
    ).unwrap();
    assert_eq!(layout.names(), ["cache_k", "cache_v"]);
    assert_eq!(layout.shape(), [2, 1, 2, 8, 4]);
    assert_eq!(layout.element_type(), "float16");
    assert_eq!(layout.extend_chunk_length(), Some(3));
    assert_eq!(layout.kv_max(), 8);
    assert!(ResidentStepLayout::new(
        vec!["cache_k".into(), "cache_v".into()], vec![2, 1, 2, 8, 4],
        "float16".into(), None,
    ).is_ok());
    for (case, shape, element_type, extend_chunk_length) in [
        ("rank four", vec![2, 1, 8, 4], "float16", None),
        ("rank six", vec![2, 1, 2, 8, 4, 1], "float16", None),
        ("empty", vec![], "float16", None),
        ("zero dimension", vec![2, 0, 2, 8, 4], "float16", None),
        ("wrong element type", vec![2, 1, 2, 8, 4], "float32", None),
        ("zero extend chunk length", vec![2, 1, 2, 8, 4], "float16", Some(0)),
    ] {
        assert_eq!(ResidentStepLayout::new(vec!["cache_k".into()], shape, element_type.into(), extend_chunk_length),
            Err(RuntimeFailure::AssetMismatch), "{case}");
    }
}
