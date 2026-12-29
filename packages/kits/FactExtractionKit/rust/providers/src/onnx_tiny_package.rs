use model_runtime_kit::export_receipt::FILE_NAME as RECEIPT_FILE_NAME;
use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};

mod charged_peak_bytes;
mod graph_prefill_tokens;
mod onnx_tiny_package_backend;
mod onnx_tiny_package_descriptor;
mod tiny_backend;
mod worker_config;

pub(crate) use tiny_backend::TinyBackend;

pub struct OnnxTinyPackage;

impl OnnxTinyPackage {
    pub const ARCHITECTURE: &'static str = "nuextract-onnx-tiny";
    pub const BACKEND_ABI: &'static str = "nuextract-onnx-v1";
    pub const FILE_NAMES: [&'static str; 6] = [
        "prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data", "tokenizer.json",
        "export-receipt.json",
    ];

    pub fn graph_file_names() -> &'static [&'static str] {
        &Self::FILE_NAMES[..4]
    }

    pub fn validate(descriptor: &ModelPackageDescriptor) -> Result<(), RuntimeFailure> {
        if descriptor.architecture != Self::ARCHITECTURE || descriptor.backend_abi != Self::BACKEND_ABI {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        let mut required = Self::FILE_NAMES.iter().filter(|name| **name != RECEIPT_FILE_NAME);
        if !required.all(|name| descriptor.assets.iter().any(|asset| asset.name == *name)) {
            return Err(RuntimeFailure::AssetMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "onnx_tiny_package/tests.rs"]
mod tests;
