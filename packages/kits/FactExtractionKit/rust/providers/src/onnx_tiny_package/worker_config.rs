use std::path::{Path, PathBuf};

use model_runtime_kit::export_receipt::FILE_NAME as RECEIPT_FILE_NAME;
use model_runtime_kit::{raw_digest, ModelPackageDescriptor, RuntimeFailure};

use super::graph_prefill_tokens::graph_prefill_tokens;
use super::OnnxTinyPackage;
use crate::{NuExtractExportReceipt, NuExtractReceiptFields, NuExtractWorkerConfig};

const DEFAULT_PREFILL_TOKENS: usize = 1024;

impl OnnxTinyPackage {
    pub fn worker_config(descriptor: &ModelPackageDescriptor) -> Result<NuExtractWorkerConfig, RuntimeFailure> {
        Self::validate(descriptor)?;
        let asset = |name: &str| descriptor.assets.iter().find(|asset| asset.name == name);
        let prefill_graph = PathBuf::from(&asset("prefill_b.onnx").ok_or(RuntimeFailure::AssetMismatch)?.path);
        let package = prefill_graph.parent().ok_or(RuntimeFailure::AssetMismatch)?.to_path_buf();
        let tokenizer = PathBuf::from(&asset("tokenizer.json").ok_or(RuntimeFailure::AssetMismatch)?.path);
        let receipt_prefill = match asset(RECEIPT_FILE_NAME) {
            Some(receipt) => receipt_prefill_tokens(&package, &receipt.sha256)?,
            None => None,
        };
        let prefill_tokens = receipt_prefill
            .or_else(|| std::fs::read(&prefill_graph).ok().and_then(|graph| graph_prefill_tokens(&graph)))
            .unwrap_or(DEFAULT_PREFILL_TOKENS);
        Ok(NuExtractWorkerConfig::tiny_v1_5(package, tokenizer, descriptor.checkpoint_revision.clone(), prefill_tokens))
    }
}

fn receipt_prefill_tokens(package: &Path, sha256: &str) -> Result<Option<usize>, RuntimeFailure> {
    let Some((bytes, fields)) = NuExtractReceiptFields::read(&NuExtractExportReceipt::path_in(package))
        .map_err(|_| RuntimeFailure::UnsupportedPackage)?
    else {
        return Ok(None);
    };
    if raw_digest(&bytes) != sha256 {
        return Err(RuntimeFailure::AssetMismatch);
    }
    Ok(fields.prefill_tokens)
}
