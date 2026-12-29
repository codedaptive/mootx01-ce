// codechi:test zut
use super::zeroed_states::zeroed_states;
use half::f16;
use model_runtime_kit::{ResidentStepLayout, RuntimeFailure};

#[test]
fn zeroed_states_preserves_order_and_refuses_overflow() {
    let layout = ResidentStepLayout::new(vec!["cache_k".into(), "cache_v".into()],
        vec![2, 1, 2, 8, 4], "float16".into(), None).unwrap();
    let states = zeroed_states(&layout).unwrap();
    assert_eq!(states.len(), 2);
    for (index, name) in ["cache_k", "cache_v"].into_iter().enumerate() {
        assert_eq!(states[index].0, name);
        assert_eq!(states[index].1.len(), 128);
        assert!(states[index].1.iter().all(|value: &f16| value.to_bits() == 0), "{name}");
    }
    let overflow = ResidentStepLayout::new(vec!["cache_k".into()],
        vec![usize::MAX, 2, 1, 1, 1], "float16".into(), None).unwrap();
    assert_eq!(zeroed_states(&overflow), Err(RuntimeFailure::AssetMismatch));
}
