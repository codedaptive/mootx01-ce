use super::categories_columns::categories_columns;
use super::{MemberTokenizer, INVALID_MEMBER};
use crate::gliclass_member::MEMBER_MANIFEST;
use crate::onnx_graph::{onnx_external_weights, onnx_member_keys, ARCTIC_INPUTS};
use crate::ArcticMemberManifest;
use std::ops::Range;
use std::path::Path;

pub(super) struct OnnxArcticMemberParts {
    pub(super) files: Vec<String>,
    pub(super) labels: Vec<String>,
    pub(super) temperature: f64,
    pub(super) columns: Range<usize>,
    pub(super) output: String,
    pub(super) length: usize,
    pub(super) tokenizer: MemberTokenizer,
}

pub(super) fn onnx_arctic_member_parts(directory: &Path) -> Result<OnnxArcticMemberParts, String> {
    let manifest = ArcticMemberManifest::load(directory)?;
    let keys = std::fs::read(directory.join(MEMBER_MANIFEST)).map_err(|_| INVALID_MEMBER.to_string())?;
    if !onnx_member_keys(&keys, &ARCTIC_INPUTS) {
        return Err(INVALID_MEMBER.into());
    }
    let files = member_files(directory)?;
    let columns = categories_columns(manifest.output.as_ref(), manifest.labels().len())?;
    let output = manifest.output.as_ref().map(|output| output.name.clone()).ok_or(INVALID_MEMBER)?;
    let length = *manifest.sequence_lengths().first().ok_or(INVALID_MEMBER)?;
    Ok(OnnxArcticMemberParts {
        files,
        labels: manifest.labels().to_vec(),
        temperature: manifest.temperature,
        columns,
        output,
        length,
        tokenizer: MemberTokenizer::load(directory)?,
    })
}

fn member_files(directory: &Path) -> Result<Vec<String>, String> {
    let tokenizer = match (directory.join("vocab.txt").is_file(), directory.join("tokenizer.json").is_file()) {
        (true, false) => "vocab.txt",
        (false, true) => "tokenizer.json",
        _ => return Err(INVALID_MEMBER.into()),
    };
    let files = [MEMBER_MANIFEST, "model.onnx", tokenizer];
    if !files.iter().all(|name| directory.join(name).is_file()) {
        return Err(INVALID_MEMBER.into());
    }
    let weights = onnx_external_weights(directory).map_err(|_| INVALID_MEMBER.to_string())?;
    Ok(files.into_iter().map(String::from).chain(weights).collect())
}
