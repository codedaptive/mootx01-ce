use std::path::Path;

pub fn installed_package_keys(kind:&str,directory:&Path)->Result<Vec<(String,String)>,String> {
    let text=|key:&str,path:&Path|(key.to_string(),path.display().to_string());
    match kind {
        "base" | "adapter" => Ok(vec![]),
        "finder" => Ok(vec![text("selector_package",directory)]),
        "judge" => Ok(vec![text("judge_package",directory)]),
        "extractor" => Ok(vec![text("onnx_asset",directory),text("tokenizer",&directory.join("tokenizer.json"))]),
        "lattice-classifier" => Ok(vec![text("classifier_onnx_asset",&directory.join("model.onnx"))]),
        other => Err(format!("unsupported model package kind {other}")),
    }
}
