use model_runtime_kit::{PinnedFile, ResidentBaseAsset, ResidentBaseLoadRecord, ResidentBaseStep};

pub(crate) fn record() -> ResidentBaseLoadRecord {
    ResidentBaseLoadRecord {
        kv_max: 128, prefill_input_length: 32, bound_adapter_input_count: 8,
        bound_adapter: "contact-v1".into(), advertised_maximum_input: 2048,
        run_id: "AABBCCDD-0000-4000-8000-000000000001".parse().unwrap(),
        assets: vec![
            ResidentBaseAsset { step: ResidentBaseStep::Prefill, path: "prefill.onnx".into(), function: Some("prefill".into()),
                files: vec![PinnedFile { path: "prefill.onnx".into(), sha256: "aaa".into(), bytes: 1 }] },
            ResidentBaseAsset { step: ResidentBaseStep::Decode, path: "decode.aimodel".into(), function: None,
                files: vec![PinnedFile { path: "decode.aimodel/model.mil".into(), sha256: "bbb".into(), bytes: 2 },
                    PinnedFile { path: "decode.aimodel/weights/weight.bin".into(), sha256: "ccc".into(), bytes: 3 }] },
        ],
    }
}
