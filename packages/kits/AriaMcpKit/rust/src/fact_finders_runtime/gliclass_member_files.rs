use super::{member_folder_names, MemberFiles};
use fact_extraction_kit_providers::onnx_gliclass_member_files;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

pub(super) fn gliclass_member_files(directory: &Path, runtime: &str) -> Result<MemberFiles, RuntimeFailure> {
    match runtime {
        "gliclass-onnx" => {
            let names = member_folder_names(directory)?;
            onnx_gliclass_member_files(directory).map_err(|_| RuntimeFailure::AssetMismatch)?;
            Ok(MemberFiles {
                architecture: "gliclass-onnx",
                backend_abi: "onnx-gliclass-v1",
                names,
                checkpoint: "model.onnx",
                tokenizer: Some("tokenizer.json"),
                precision: "fp16",
            })
        }
        _ => Err(RuntimeFailure::UnsupportedPackage),
    }
}
