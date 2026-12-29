use super::{member_folder_names, MemberFiles};
use fact_extraction_kit_providers::arctic_selector::ARCTIC_MEMBER_ARCHITECTURE;
use fact_extraction_kit_providers::onnx_arctic_member_files;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

pub(super) fn onnx_member_files(directory: &Path) -> Result<MemberFiles, RuntimeFailure> {
    let names = member_folder_names(directory)?;
    let admitted = onnx_arctic_member_files(directory).map_err(|_| RuntimeFailure::AssetMismatch)?;
    Ok(MemberFiles {
        architecture: ARCTIC_MEMBER_ARCHITECTURE,
        backend_abi: "onnx-arctic-selector-v1",
        names,
        checkpoint: "model.onnx",
        tokenizer: admitted.iter().any(|name| name == "tokenizer.json").then_some("tokenizer.json"),
        precision: "fp16",
    })
}
