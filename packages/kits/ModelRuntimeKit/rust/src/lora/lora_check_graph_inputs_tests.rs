// codechi:test zut
use super::{LoraBaseManifest, LoraGraphInput, LoraRefusal, lora_check_graph_inputs, lora_fixture::LoraFixture};

#[test]
fn graph_inputs_are_checked_in_manifest_order_by_name_shape_then_dtype() {
    let mut base = LoraBaseManifest::from_slice(LoraFixture::tiny().base.to_string().as_bytes()).unwrap();
    base.adapter_inputs.truncate(2);
    let mut inputs = [
        LoraGraphInput { name: "layers.0.q_proj.b".into(), shape: vec![4, 2], is_float16: true },
        LoraGraphInput { name: "layers.0.q_proj.a".into(), shape: vec![2, 3], is_float16: true },
    ];
    let refused = |reason: &str| Err(LoraRefusal::MalformedBaseManifest { reason: reason.into() });
    assert_eq!(lora_check_graph_inputs(&base, &inputs, "decode"), Ok(()));
    assert_eq!(lora_check_graph_inputs(&base, &[], "decode"),
        refused("the decode graph is missing adapter input layers.0.q_proj.a"));
    let dtype = "the decode graph has adapter input layers.0.q_proj.a, which must be float16";
    inputs[1].is_float16 = false;
    assert_eq!(lora_check_graph_inputs(&base, &inputs[1..], "decode"), refused(dtype));
    inputs[1].shape = vec![-1, 3];
    assert_eq!(lora_check_graph_inputs(&base, &inputs, "decode"),
        refused("the decode graph has adapter input layers.0.q_proj.a of shape [-1, 3]; expected [2, 3]"));
    inputs[1].shape = vec![2, 3];
    inputs[1].is_float16 = true;
    base.adapter_inputs[0].dtype = "float32".into();
    assert_eq!(lora_check_graph_inputs(&base, &inputs, "decode"), refused(dtype));
}
