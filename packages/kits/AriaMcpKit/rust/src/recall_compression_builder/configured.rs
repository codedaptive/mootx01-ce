//! `configured`: the native LLMLingua package descriptor built from installed
//! assets, with `file` hashing each asset.
use std::{fs::File,io::Read,path::Path};
use model_runtime_kit::{ModelAsset,ModelPackageDescriptor};
use sha2::{Digest,Sha256};
use super::ort_library_setting::ort_library_setting;

/// Build an identity without loading ONNX Runtime or the model. Legacy Candle
/// settings deliberately do not select a substitute for the requested model.
pub(super) fn configured(config: &serde_json::Value)
    -> Result<(ModelPackageDescriptor, std::path::PathBuf, std::path::PathBuf), &'static str> {
    let model = match config.get("model") {
        None => "mbert",
        Some(value) => value.as_str().ok_or("model must be mbert or xlmr")?,
    };
    let architecture = match model {
        "mbert" => "llmlingua2-mbert-onnx",
        "xlmr" => "llmlingua2-xlmr-onnx",
        _ => return Err("model must be mbert or xlmr"),
    };
    let precision = match config.get("precision") {
        None => "dynamic-int8-w8a8",
        Some(value) => value.as_str().ok_or("unsupported ONNX precision")?,
    };
    if precision != "dynamic-int8-w8a8" { return Err("unsupported ONNX precision"); }
    let version = config.get("version").and_then(|v|v.as_str()).filter(|s|!s.trim().is_empty())
        .ok_or("missing checkpoint version")?;
    let path = |name: &str| -> Result<std::path::PathBuf, &'static str> {
        let path = config.get(name).and_then(|v|v.as_str()).map(std::path::PathBuf::from)
            .ok_or("missing required model asset path")?;
        if !path.is_absolute() || !path.is_file() {return Err("model assets must be installed absolute file paths");}
        Ok(path)
    };
    let weights = path("onnx_model")?;
    let tokenizer = path("tokenizer_json")?;
    let budget = path("budget_tokenizer")?;
    let mut assets = vec![file("model.onnx", &weights).ok_or("cannot hash ONNX model")?,
        file("tokenizer.json", &tokenizer).ok_or("cannot hash tokenizer")?,
        file("cl100k_base.tiktoken", &budget).ok_or("cannot hash budget tokenizer")?];
    if config.get("config_json").is_some() {
        let model_config = path("config_json")?;
        let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&model_config)
            .map_err(|_|"cannot read model configuration")?).map_err(|_|"invalid model configuration")?;
        let expected = if architecture == "llmlingua2-mbert-onnx" {"bert"} else {"xlm-roberta"};
        if value.get("model_type").and_then(|v|v.as_str()) != Some(expected) {
            return Err("model configuration does not match selected profile");
        }
        assets.push(file("config.json", &model_config).ok_or("cannot hash model configuration")?);
    }
    // ORT is loaded once per process. Its exact installed library participates in
    // package identity; selecting another library later fails rather than swaps it.
    let library = match ort_library_setting(
        config, crate::process_model_runtime::physical_memory_bytes(), cfg!(target_os="ios"),
    ) {
        Some(value) => {
            let path = value.as_str().map(std::path::PathBuf::from)
                .ok_or("missing required model asset path")?;
            if !path.is_absolute() || !path.is_file() {return Err("model assets must be installed absolute file paths");}
            path
        },
        None => std::env::var_os("ORT_DYLIB_PATH").map(std::path::PathBuf::from)
            .ok_or("install ONNX Runtime and set ort_library or ORT_DYLIB_PATH")?,
    };
    assets.push(file("ort-library", &library).ok_or("cannot hash ONNX Runtime library")?);
    let (installed, peak) = crate::process_model_runtime::measured_charge(&mut assets, &weights)
        .map_err(|failure| match failure {
            model_runtime_kit::RuntimeFailure::ResourceDenied => "the package's peak exceeds the process budget",
            _ => "invalid measured-peak receipt beside the ONNX model",
        })?;
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: version.into(),
        tokenizer_hash: assets[1].sha256.clone(), assets,
        architecture: architecture.into(), precision: precision.into(),
        backend_abi: "onnx-llmlingua2-token-scores-v2".into(), adapter_version: "2".into(),
        supported_task_kinds: ["token-scoring".into(), "structured-generation".into()].into(),
        languages: ["multilingual".into()].into(), input_limit: 16_384, output_limit: 512,
        installed_bytes: installed, estimated_peak_bytes: peak,
    };
    descriptor.package_id = descriptor.derived_package_id().map_err(|_|"invalid package identity")?;
    descriptor.validate_identity().map_err(|_|"invalid package descriptor")?;
    Ok((descriptor, tokenizer, budget))
}

fn file(name:&str,path:&Path)->Option<ModelAsset> {
    if !path.is_absolute() {return None;}
    let mut input=File::open(path).ok()?;let mut hash=Sha256::new();let mut count=0i64;
    let mut buffer=[0u8;1<<20];
    loop {let n=input.read(&mut buffer).ok()?;if n==0 {break;}
        count=count.checked_add(n as i64)?;hash.update(&buffer[..n]);}
    Some(ModelAsset::new(name,path.display().to_string(),
        hash.finalize().iter().map(|byte|format!("{byte:02x}")).collect::<String>(),count))
}
