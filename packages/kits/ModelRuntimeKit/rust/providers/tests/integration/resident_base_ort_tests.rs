// codechi:test zit
use super::resident_base_ort_support::{inputs, Packages};
use half::f16;
use model_runtime_kit::{LoraAdapterBoundRequest, LoraRefusal, ModelComputeUnit, ResidentAdapterChoice, ResidentBaseStep};
use model_runtime_kit_providers::{OnnxResidentBase, ResidentBase};
use ort::{session::Session, value::{DynValue, Tensor}};
use std::path::Path;
use uuid::Uuid;

const X_ECHO: [u16; 64] = [
    0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00,
    0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00, 0x3c00,
    0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800,
    0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800,
    0x3400, 0x3400, 0x3400, 0x3400, 0x3400, 0x3400, 0x3400, 0x3400,
    0x3400, 0x3400, 0x3400, 0x3400, 0x3400, 0x3400, 0x3400, 0x3400,
    0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800,
    0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800,
];
const Y_ECHO: [u16; 64] = [
    0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00,
    0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00, 0xbc00,
    0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800,
    0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800, 0xb800,
    0xb400, 0xb400, 0xb400, 0xb400, 0xb400, 0xb400, 0xb400, 0xb400,
    0xb400, 0xb400, 0xb400, 0xb400, 0xb400, 0xb400, 0xb400, 0xb400,
    0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800,
    0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800, 0x3800,
];

#[test]
#[ignore = "requires ONNX Runtime: set ORT_DYLIB_PATH to the library"]
fn resident_cache_states_and_swapped_adapters() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/integration/fixtures/resident_cache");
    let packages = Packages::new(&fixtures);
    packages.adapter("zero-pkg", [[0; 8]; 8]);
    packages.adapter("x", [[0x3c00; 8], [0x3800; 8], [0x3800; 8], [0x3400; 8],
        [0x3400; 8], [0x3000; 8], [0xb800; 8], [0xb400; 8]]);
    packages.adapter("y", [[0xbc00; 8], [0xb800; 8], [0xb800; 8], [0xb400; 8],
        [0xb400; 8], [0xb000; 8], [0x3800; 8], [0x3400; 8]]);
    let base = OnnxResidentBase::load(
        &packages.0.join("base"), "prefill.onnx", "decode.onnx", None, "input_ids",
        packages.cache(), ModelComputeUnit::Cpu,
    ).unwrap();
    assert_eq!(base.charge_bytes(), 2500);
    let record = base.load_record();
    let run_id = record.run_id;
    assert_eq!(record.kv_max, 8);
    assert_eq!(record.prefill_input_length, 4);
    assert_eq!(record.assets.iter().map(|a| (a.step, a.path.as_str())).collect::<Vec<_>>(), [
        (ResidentBaseStep::Prefill, "prefill.onnx"), (ResidentBaseStep::Decode, "decode.onnx"),
    ]);
    let layout = base.step_layout();
    assert_eq!(layout.names(), ["cache_k", "cache_v"]);
    assert_eq!(layout.shape(), [2, 1, 2, 8, 4]);
    assert_eq!(layout.element_type(), "float16");
    assert_eq!(layout.extend_chunk_length(), None);
    let states = base.fresh_states().unwrap();
    assert_eq!(states.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["cache_k", "cache_v"]);
    for (_, value) in &states {
        let (shape, data) = value.try_extract_tensor::<f16>().unwrap();
        assert_eq!(shape.as_ref(), &[2, 1, 2, 8, 4]);
        assert!(data.iter().all(|v| v.to_bits() == 0));
    }
    let request = |id: &str| LoraAdapterBoundRequest {
        request_id: Uuid::new_v4(), adapter_id: id.into(), rendered_input: b"text".to_vec(),
        maximum_output_tokens: 1, deadline_millis: i64::MAX,
    };
    let value = |values: &[(String, DynValue)], name: &str| -> Vec<f16> {
        values.iter().find(|(n, _)| n == name).unwrap().1.try_extract_tensor::<f16>().unwrap().1.to_vec()
    };
    let mut prefill_feed = inputs(false);
    prefill_feed.extend(states);
    let mut plain_prefill = Session::builder().unwrap().commit_from_file(fixtures.join("plain/prefill.onnx")).unwrap();
    let mut reference_feed = inputs(false);
    reference_feed.extend(base.fresh_states().unwrap());
    let reference = plain_prefill.run(reference_feed).unwrap();
    let prefill = base.prefill(&request("zero-pkg"), ResidentAdapterChoice::Named, prefill_feed).unwrap();
    assert_eq!(prefill.iter().find(|(n, _)| n == "logits").unwrap().1.try_extract_tensor::<f32>().unwrap().1.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        reference["logits"].try_extract_tensor::<f32>().unwrap().1.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    assert!(!prefill.iter().any(|(name, _)| name.starts_with("present_")));
    for (name, expected) in [("cache_k", 1.0), ("cache_v", 2.0)] {
        assert_eq!(value(&prefill, name), vec![f16::from_f32(expected); 128]);
    }
    let mut reference_feed = inputs(true);
    for name in ["cache_k", "cache_v"] {
        reference_feed.push((name.into(), Tensor::from_array(([2, 1, 2, 8, 4], value(&prefill, name))).unwrap().into_dyn()));
    }
    let mut plain_decode = Session::builder().unwrap().commit_from_file(fixtures.join("plain/decode.onnx")).unwrap();
    let reference = plain_decode.run(reference_feed).unwrap();
    let prefill_echo = value(&prefill, "lora_echo");
    let mut decode_feed = inputs(true);
    decode_feed.extend(prefill.into_iter().filter(|(name, _)| name == "cache_k" || name == "cache_v"));
    let decode = base.decode(&request("zero-pkg"), ResidentAdapterChoice::Named, decode_feed).unwrap();
    assert_eq!(decode.iter().find(|(n, _)| n == "logits").unwrap().1.try_extract_tensor::<f32>().unwrap().1.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        reference["logits"].try_extract_tensor::<f32>().unwrap().1.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    assert!(!decode.iter().any(|(name, _)| name.starts_with("present_")));
    for (name, expected) in [("cache_k", 2.0), ("cache_v", 4.0)] {
        assert_eq!(value(&decode, name), vec![f16::from_f32(expected); 128]);
    }
    let absent = request("absent");
    for (is_decode, expected) in [(false, prefill_echo), (true, value(&decode, "lora_echo"))] {
        let mut feed = inputs(is_decode);
        feed.extend(base.fresh_states().unwrap());
        let output = if is_decode {
            base.decode(&absent, ResidentAdapterChoice::Zero, feed)
        } else {
            base.prefill(&absent, ResidentAdapterChoice::Zero, feed)
        }.unwrap();
        assert_eq!(value(&output, "lora_echo"), expected, "decode={is_decode}");
        let mut feed = inputs(is_decode);
        feed.extend(base.fresh_states().unwrap());
        let error = if is_decode {
            base.decode(&absent, ResidentAdapterChoice::Named, feed)
        } else {
            base.prefill(&absent, ResidentAdapterChoice::Named, feed)
        }.err().unwrap();
        assert_eq!(error.downcast_ref::<LoraRefusal>(), Some(&LoraRefusal::AdapterNotInstalled { adapter: "absent".into() }));
    }
    for (id, expected) in [("x", X_ECHO), ("y", Y_ECHO), ("x", X_ECHO)] {
        for is_decode in [false, true] {
            let mut feed = inputs(is_decode);
            feed.extend(base.fresh_states().unwrap());
            let output = if is_decode { base.decode(&request(id), ResidentAdapterChoice::Named, feed) } else { base.prefill(&request(id), ResidentAdapterChoice::Named, feed) }.unwrap();
            assert_eq!(value(&output, "lora_echo").iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected,
                "{id} decode={is_decode}");
            assert_eq!(base.load_record().run_id, run_id);
        }
    }
}
