//! `select_config`: the recall-compression profile chosen from settings and
//! installed capacity.

/// Defaults depend on installed capacity, while explicit choices remain subject
/// to the runtime manager's normal admission check. Automatic selection never
/// reinterprets a legacy single-profile asset as a different architecture.
pub(super) fn select_config(config:&serde_json::Value, memory:Option<u64>, is_ios:bool)
    ->Result<Option<serde_json::Value>, &'static str> {
    const GIB:u64=1024*1024*1024;
    let requested=match config.get("model") {
        None=>"auto", Some(value)=>value.as_str().ok_or("invalid recall compression model")?,
    };
    let automatic=requested=="auto";
    let selected=match requested {
        "auto" if is_ios=>"mbert",
        "auto"=>match memory {
            Some(bytes) if bytes>24*GIB=>"xlmr",
            Some(bytes) if bytes>16*GIB=>"mbert",
            _=>"mootdd",
        },
        "mbert"|"xlmr"|"mootdd"=>requested,
        _=>return Err("model must be auto, mootdd, mbert or xlmr"),
    };
    if selected=="mootdd" {return Ok(None);}
    let mut merged=config.as_object().cloned().ok_or("invalid recall compression settings")?;
    let profile=config.get("profiles").and_then(|value|value.get(selected));
    if automatic && profile.is_none() {
        return Err("automatically selected model profile is not installed");
    }
    if let Some(profile)=profile {
        let profile=profile.as_object().ok_or("invalid selected model profile")?;
        // A selected profile owns its model and tokenizer even for an explicit
        // override. Partial profiles cannot borrow another architecture's assets.
        if profile.get("onnx_model").and_then(|v|v.as_str()).is_none()
            || profile.get("tokenizer_json").and_then(|v|v.as_str()).is_none() {
            return Err("selected model profile requires its own ONNX model and tokenizer");
        }
        if automatic {
            for key in ["onnx_model","tokenizer_json","config_json","safetensors","coreai_asset","vocab_file"] {
                merged.remove(key);
            }
        }
        // Precision is a shared option unless overridden by the selected
        // profile; configured() must reject an unsupported requested format.
        merged.extend(profile.iter().map(|(key,value)|(key.clone(),value.clone())));
    }
    merged.remove("profiles");
    merged.insert("model".into(),serde_json::Value::String(selected.into()));
    Ok(Some(serde_json::Value::Object(merged)))
}
