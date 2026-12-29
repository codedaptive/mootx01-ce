// codechi:test rit
use super::*;

#[test]
fn family_padding_masks_and_boundaries() {
    for (special,vocabulary) in [((101,102,0),119_647),((0,2,1),250_102)] {
        let (ids,mask,length)=prepare(ScoreInput{ids:vec![special.0,42,special.1],attention_mask:None},special,vocabulary).unwrap();
        assert_eq!(length,3);assert_eq!(ids[3],special.2 as i64);assert_eq!(&mask[..3],&[1,1,1]);
        assert_eq!(mask.iter().sum::<i64>(),3);
        assert!(prepare(ScoreInput{ids:vec![special.0,special.1],attention_mask:None},special,vocabulary).is_err());
        assert!(prepare(ScoreInput{ids:vec![special.0;513],attention_mask:None},special,vocabulary).is_err());
        assert!(prepare(ScoreInput{ids:vec![7,42,special.1],attention_mask:None},special,vocabulary).is_err());
        assert!(prepare(ScoreInput{ids:vec![special.0,42,8],attention_mask:None},special,vocabulary).is_err());
        assert!(prepare(ScoreInput{ids:vec![special.0,42,special.1,9],attention_mask:Some(vec![1,1,1,0])},special,vocabulary).is_err());
        assert!(prepare(ScoreInput{ids:vec![special.0,42,special.1],attention_mask:Some(vec![1,0,1])},special,vocabulary).is_err());
        let mut full=vec![42;512];full[0]=special.0;
        assert!(prepare(ScoreInput{ids:full.clone(),attention_mask:None},special,vocabulary).is_ok());
        full.pop();assert!(prepare(ScoreInput{ids:full,attention_mask:None},special,vocabulary).is_err());
    }
    assert!(prepare(ScoreInput{ids:vec![3,42,3],attention_mask:None},(0,2,1),250_102).is_err());
    for (special,last_accepted,first_refused) in [((101,102,0),119_646,119_647),((0,2,1),250_101,250_102)] {
        let vocabulary=first_refused;
        assert!(prepare(ScoreInput{ids:vec![special.0,last_accepted,special.1],attention_mask:None},special,vocabulary).is_ok(),
            "{last_accepted} accepted");
        assert_eq!(prepare(ScoreInput{ids:vec![special.0,first_refused,special.1],attention_mask:None},special,vocabulary).err(),
            Some(RuntimeFailure::InferenceFailed),"{first_refused} refused");
    }
}
#[test]
fn stable_keep_class_and_bad_logits() {
    let mut logits=vec![0.;1024];logits[0]=10000.;logits[1]=10001.;
    let p=probabilities(&logits).unwrap();assert!((p[0]-0.7310585786).abs()<1e-9);
    assert!(probabilities(&logits[..1023]).is_err());
    logits[2]=f32::NAN;assert!(probabilities(&logits).is_err());
}
#[test]
fn the_placement_line_names_both_units_and_the_fallback() {
    for (placement, expected) in [
        (LLMLinguaPlacement { requested_unit: "neural-engine", unit: "gpu", fallback_reason: Some("neural-engine: plan refused".into()) },
         "llmlingua: requested neural-engine, loaded on gpu (fallback: neural-engine: plan refused)"),
        (LLMLinguaPlacement { requested_unit: "cpu", unit: "cpu", fallback_reason: None }, "llmlingua: requested cpu, loaded on cpu"),
    ] {
        assert_eq!(placement.to_string(), expected, "{expected}");
    }
}
/// One intra-op thread unless the hosting process passes its setting.
#[test]
fn the_intra_op_thread_count_is_one_unless_set() {
    assert_eq!(LLMLinguaOnnxBackendFactory::default().intra_threads.max(1), 1);
    assert_eq!(LLMLinguaOnnxBackendFactory::with_runtime_library("x").intra_threads, 1);
    assert_eq!(LLMLinguaOnnxBackendFactory::with_runtime_library("x").with_intra_threads(0).intra_threads, 1);
    assert_eq!(LLMLinguaOnnxBackendFactory::with_runtime_library("x").with_intra_threads(6).intra_threads, 6);
}
#[test]
fn missing_runtime_is_unavailable() {
    assert_eq!(LLMLinguaOnnxBackendFactory::with_runtime_library("relative/missing").initialize(), Err(RuntimeFailure::UnavailableBackend));
}
#[test]
fn fp16_keep_probabilities_are_the_logistic_of_the_keep_logit() {
    let mut logits = vec![half::f16::ZERO; WINDOW];
    logits[0] = half::f16::from_f32(1.0); logits[1] = half::f16::from_f32(-1.0);
    let p = keep_probabilities(&logits).unwrap();
    assert!((p[0] - 0.7310585786).abs() < 1e-3 && (p[1] - 0.2689414214).abs() < 1e-3 && (p[2] - 0.5).abs() < 1e-9);
    logits[3] = half::f16::from_f32(7.0); logits[4] = half::f16::from_f32(7.5);
    let near = keep_probabilities(&logits).unwrap();
    assert!(near[3] < near[4]);
    logits[2] = half::f16::NAN; assert!(keep_probabilities(&logits).is_err());
    logits[2] = half::f16::INFINITY; assert!(keep_probabilities(&logits).is_err());
    assert!(keep_probabilities(&logits[..WINDOW - 1]).is_err());
    assert_eq!((Form::parse(PRECISION_INT8), Form::parse(PRECISION_FP16), Form::parse("fp32")), (Some(Form::Int8), Some(Form::Fp16), None));
}
/// Opt-in integration proof against an exported real checkpoint. The fixture
/// contains independent Python ONNX Runtime scores, not synthetic logits.
#[test]
#[ignore = "requires installed ONNX Runtime and exported LLMLingua model"]
fn native_checkpoint_matches_reference_and_unloads() {
    let root=PathBuf::from(std::env::var_os("LLMLINGUA_ONNX_PROOF_DIR").expect("proof directory"));
    let assets:Vec<model_runtime_kit::ModelAsset>=serde_json::from_slice(&std::fs::read(root.join("assets.json")).unwrap()).unwrap();
    let mut descriptor=ModelPackageDescriptor{package_id:String::new(),checkpoint_revision:"local-onnx-export-proof".into(),
        tokenizer_hash:String::new(),architecture:std::env::var("LLMLINGUA_ONNX_PROOF_ARCH").unwrap_or_else(|_|"llmlingua2-mbert-onnx".into()),precision:PRECISION_INT8.into(),
        backend_abi:"onnx-llmlingua2-token-scores-v2".into(),adapter_version:"1".into(),
        supported_task_kinds:["token-scoring".into(),"structured-generation".into()].into_iter().collect(),
        languages:["multilingual".into()].into_iter().collect(),input_limit:512,output_limit:512,
        installed_bytes:assets.iter().map(|a|a.bytes).sum(),estimated_peak_bytes:2_000_000_000,assets};
    descriptor.package_id=descriptor.derived_package_id().unwrap();
    let reference:serde_json::Value=serde_json::from_slice(&std::fs::read(root.join("reference.json")).unwrap()).unwrap();
    let request=StructuredGenerationRequest{request_id:uuid::Uuid::new_v4(),rendered_input:serde_json::to_vec(&reference).unwrap(),
        maximum_output_tokens:512,deadline_millis:now_millis()+120_000};
    let mut backend=LLMLinguaOnnxBackendFactory::default().load(&descriptor).unwrap();
    let cancel=AtomicBool::new(false);
    let actual:serde_json::Value=serde_json::from_slice(&backend.generate(&request,&cancel).unwrap().bytes).unwrap();
    let actual=actual["scores"].as_array().unwrap();let expected=reference["scores"].as_array().unwrap();
    assert_eq!(actual.len(),512);
    for (a,b) in actual.iter().zip(expected) {assert!((a.as_f64().unwrap()-b.as_f64().unwrap()).abs()<1e-5);}
    cancel.store(true,Ordering::Release);assert!(matches!(backend.generate(&request,&cancel),Err(RuntimeFailure::Cancelled)));
    cancel.store(false,Ordering::Release);backend.unload();
    assert!(matches!(backend.generate(&request,&cancel),Err(RuntimeFailure::UnavailableBackend)));
}
#[test]
fn the_host_registration_matches_the_onnx_architectures() {
    let registration=llmlingua_host_registration(None);
    assert_eq!(registration.name,"llmlingua2-onnx");
    for (architecture,precision,expected) in [("llmlingua2-mbert-onnx","fp16",true),("llmlingua2-xlmr-onnx","fp16",true),
        ("llmlingua2-mbert-onnx","dynamic-int8-w8a8",true),("llmlingua2-mbert-coreai","fp16",false),("gliclass-candle","fp16",false)] {
        let descriptor:ModelPackageDescriptor=serde_json::from_str(&serde_json::json!({"packageID":"p",
            "checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":architecture,"precision":precision,
            "backendABI":"b","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],
            "inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}).to_string()).unwrap();
        assert_eq!((registration.matches)(&descriptor),expected,"{architecture}");
    }
}
#[test]
fn llmlingua_load_backend_refuses_before_loading() {
    let ort=serde_json::json!([{"name":"ort-library","path":"/unused","sha256":"0".repeat(64),"bytes":0}]);
    for (precision,assets,expected) in [("fp16",serde_json::json!([]),RuntimeFailure::AssetMismatch),
        ("int4",ort,RuntimeFailure::UnsupportedPackage),("int4",serde_json::json!([]),RuntimeFailure::UnsupportedPackage)] {
        let mut descriptor:ModelPackageDescriptor=serde_json::from_str(&serde_json::json!({"packageID":"p",
            "checkpointRevision":"r","assets":assets,"tokenizerHash":"","architecture":"llmlingua2-mbert-onnx",
            "precision":precision,"backendABI":"b","adapterVersion":"a","supportedTaskKinds":["token-scoring"],
            "languages":["en"],"inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}).to_string()).unwrap();
        descriptor.package_id=descriptor.derived_package_id().unwrap();
        assert_eq!(descriptor.validate_identity(),Ok(()),"{precision}");
        assert_eq!(load_llmlingua_onnx_backend(&descriptor,None).err(),Some(expected),"{precision}");
    }
}
#[test]
fn preferred_unit_starts_int8_at_the_gpu_and_fp16_at_the_engine() {
    use model_runtime_kit::ModelComputeUnit;
    for (form, expected) in [(Form::Int8, ModelComputeUnit::Gpu), (Form::Fp16, ModelComputeUnit::NeuralEngine)] {
        assert_eq!(preferred_unit(form), expected, "{form:?}");
    }
}
