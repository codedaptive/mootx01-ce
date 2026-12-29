// codechi:test zit
//! Recall-compression profile selection tests.
use serde_json::json;
use super::select_config::select_config;
#[cfg(feature="native-recall-compression")]
use super::configured::configured;
const GIB:u64=1024*1024*1024;
fn profiles()->serde_json::Value {json!({"enabled":true,"version":"shared-revision",
    "budget_tokenizer":"/models/cl100k_base.tiktoken","ort_library":"/models/ort",
    "profiles":{"mbert":{"onnx_model":"/models/bert.onnx","tokenizer_json":"/models/bert.json"},
                "xlmr":{"onnx_model":"/models/xlm.onnx","tokenizer_json":"/models/xlm.json"}}})}
fn model(config:&serde_json::Value,memory:Option<u64>,ios:bool)->Option<String> {
    select_config(config,memory,ios).unwrap().map(|v|v["model"].as_str().unwrap().to_string())
}
#[test]
fn automatic_capacity_boundaries_and_ios_override() {
    let config=profiles();
    for memory in [None,Some(0),Some(8*GIB),Some(16*GIB)] {assert_eq!(model(&config,memory,false),None);}
    for memory in [16*GIB+1,20*GIB,24*GIB] {assert_eq!(model(&config,Some(memory),false).as_deref(),Some("mbert"));}
    for memory in [24*GIB+1,32*GIB,128*GIB] {assert_eq!(model(&config,Some(memory),false).as_deref(),Some("xlmr"));}
    for memory in [None,Some(8*GIB),Some(128*GIB)] {assert_eq!(model(&config,memory,true).as_deref(),Some("mbert"));}
}
#[test]
fn explicit_preferences_override_defaults_and_common_values_merge() {
    let mut config=profiles();
    for selected in ["mbert","xlmr"] {
        config["model"]=json!(selected);
        assert_eq!(model(&config,Some(8*GIB),false).as_deref(),Some(selected));
        let result=select_config(&config,None,false).unwrap().unwrap();
        assert_eq!(result["version"],"shared-revision");
        assert_eq!(result["budget_tokenizer"],"/models/cl100k_base.tiktoken");
        assert!(result.get("profiles").is_none());
    }
    config["model"]=json!("mootdd");
    assert_eq!(model(&config,Some(128*GIB),false),None);
    assert_eq!(model(&config,Some(128*GIB),true),None);
    let legacy=json!({"model":"mbert","onnx_model":"/legacy/bert.onnx","tokenizer_json":"/legacy/bert.json"});
    assert_eq!(select_config(&legacy,None,false).unwrap().unwrap()["onnx_model"],"/legacy/bert.onnx");
}
#[test]
fn explicit_partial_profiles_fail_and_common_precision_is_preserved() {
    let mut config=profiles();
    config["model"]=json!("xlmr");
    config["onnx_model"]=json!("/wrong/bert.onnx");
    config["tokenizer_json"]=json!("/wrong/bert.json");
    config["profiles"]["xlmr"]=json!({"onnx_model":"/models/xlm.onnx"});
    assert!(select_config(&config,Some(32*GIB),false).is_err());
    config=profiles();
    config["precision"]=json!("fp32");
    let selected=select_config(&config,Some(32*GIB),false).unwrap().unwrap();
    assert_eq!(selected["precision"],"fp32");
    #[cfg(feature="native-recall-compression")]
    assert_eq!(configured(&selected).unwrap_err(),"unsupported ONNX precision");
}
#[test]
fn automatic_selection_never_relabels_top_level_assets() {
    let mut config=profiles();
    config["onnx_model"]=json!("/wrong/bert.onnx");
    config["tokenizer_json"]=json!("/wrong/bert.json");
    config["config_json"]=json!("/wrong/bert-config.json");
    let chosen=select_config(&config,Some(32*GIB),false).unwrap().unwrap();
    assert_eq!(chosen["onnx_model"],"/models/xlm.onnx");
    assert!(chosen.get("config_json").is_none());
    config["profiles"].as_object_mut().unwrap().remove("xlmr");
    assert!(select_config(&config,Some(32*GIB),false).is_err());
    config["profiles"]["xlmr"]=json!({"onnx_model":"/models/xlm.onnx"});
    assert!(select_config(&config,Some(32*GIB),false).is_err());
}
