use super::onnx_selector_manifest::OnnxSelectorManifest;
use super::selector_model_files::selector_model_files;
use super::selector_parts_error::SelectorPartsError;
use super::standalone_output_columns::standalone_output_columns;
use crate::arctic_selector::{check_standalone_selector, template_file_digests, StandaloneHeader, WordPieceIds};
use std::ops::Range;
use std::path::Path;

pub(super) struct OnnxArcticSelectorParts {
    pub(super) files: Vec<String>,
    pub(super) header: StandaloneHeader,
    pub(super) output: String,
    pub(super) columns: Vec<(String, Range<usize>)>,
    pub(super) tokenizer: WordPieceIds,
}

pub(super) fn onnx_arctic_selector_parts(
    directory: &Path,
    expected_template_sha256: &str,
) -> Result<OnnxArcticSelectorParts, SelectorPartsError> {
    use SelectorPartsError::{Failure, Invalid};
    let manifest = OnnxSelectorManifest::read(directory).map_err(Invalid)?;
    check_standalone_selector(directory, expected_template_sha256, &manifest.header).map_err(Invalid)?;
    let columns = standalone_output_columns(&manifest.output, &manifest.header.heads).map_err(Invalid)?;
    let model_files = selector_model_files(directory).map_err(Failure)?;
    let tokenizer = WordPieceIds::load(&directory.join("vocab.txt"))
        .map_err(|_| Invalid("selector vocabulary invalid".to_string()))?;
    let templates = template_file_digests(&directory.join("templates")).map_err(Invalid)?;
    let files = ["selector_manifest.json".to_string()]
        .into_iter()
        .chain(templates.into_keys().map(|name| format!("templates/{name}")))
        .chain(["vocab.txt".to_string()])
        .chain(model_files)
        .collect();
    Ok(OnnxArcticSelectorParts { files, header: manifest.header, output: manifest.output.name, columns, tokenizer })
}
