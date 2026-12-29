use super::cross_encoder_v2_fields::cross_encoder_v2_head;
use super::lazy_fact_judge::LazyFactJudge;
use super::manifest::Manifest;
use super::manifest_checks::{check_max_tokens, check_roles, own_prompt_format};
use super::model_files::check_model_files;
use super::support::{invalid, sha256};
use super::verify_files::verify_files;
use crate::judge_start_chip::check_judge_start_chip;
use crate::check_judge_vitisai::check_judge_vitisai;
use super::{
    FactJudgeDefaults, FactJudgeLoader, CROSS_ENCODER_ARCHITECTURE,
    CROSS_ENCODER_V2_ARCHITECTURE, JUDGE_MANIFEST_NAME, JUDGE_MANIFEST_SCHEMA_VERSION, STUB_JUDGE_ARCHITECTURE,
    STUB_JUDGE_TABLE_NAME,
};
use fact_extraction_kit::{FactExtractionError, FactJudge};
use model_runtime_kit::ModelComputeUnit;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A validated judge package and its judge (a model judge's model loads on the judge's
/// first call).
pub struct FactJudgePackage {
    pub architecture: String,
    pub runtime: Option<String>,
    pub prompt_format: String,
    pub template_sha256: String,
    /// SHA-256 of the manifest bytes. It covers the architecture, the
    /// template digest and every file hash, so the activation folds it into the
    /// extractor's execution identity: changing the judge re-extracts.
    pub identity: String,
    /// The package directory.
    pub directory: PathBuf,
    /// Package-relative path → SHA-256 of every file but the manifest, as the
    /// manifest pins them and this package verified them.
    pub files_sha256: BTreeMap<String, String>,
    /// The judge: the stub, or a model judge whose model loads on its first call.
    pub judge: Arc<dyn FactJudge>,
    /// Loads a judge over the package's validated files, as `judge` was.
    pub loader: FactJudgeLoader,
    /// The manifest's `default_switch` and `default_cut`.
    pub defaults: FactJudgeDefaults,
}

impl FactJudgePackage {
    pub fn load(directory: &Path, expected_template_sha256: &str) -> Result<Self, FactExtractionError> {
        let bytes = std::fs::read(directory.join(JUDGE_MANIFEST_NAME))
            .map_err(|_| invalid("judge manifest is unreadable"))?;
        let defaults = FactJudgeDefaults::from_manifest(&bytes).map_err(invalid)?;
        let manifest: Manifest =
            serde_json::from_slice(&bytes).map_err(|_| invalid("judge manifest is invalid"))?;
        if manifest.schema_version != JUDGE_MANIFEST_SCHEMA_VERSION {
            return Err(invalid("unsupported judge manifest schema_version"));
        }
        let model = match manifest.architecture.as_str() {
            STUB_JUDGE_ARCHITECTURE => false,
            CROSS_ENCODER_ARCHITECTURE | CROSS_ENCODER_V2_ARCHITECTURE => true,
            _ => return Err(invalid("unsupported judge architecture")),
        };
        if model {
            crate::judge_runtime_rule::check_judge_runtime(manifest.runtime.as_deref())?;
        } else if manifest.runtime.is_some() || manifest.files.is_some() || manifest.max_tokens.is_some() {
            return Err(invalid("the stub judge takes no runtime, files or max_tokens"));
        }
        if manifest.prompt_format.is_empty() {
            return Err(invalid("judge prompt_format is empty"));
        }
        if model && Some(manifest.prompt_format.as_str()) != own_prompt_format(&manifest.architecture, manifest.runtime.as_deref()) {
            return Err(invalid("judge prompt_format is not the architecture's own"));
        }
        let max_tokens = if model { Some(check_max_tokens(manifest.max_tokens)?) } else { None };
        if manifest.template_sha256 != expected_template_sha256 {
            return Err(invalid("judge template_sha256 differs from the selector library digest"));
        }
        let files = if model { Some(check_roles(&manifest)?) } else { None };
        let (start, vitisai) = match model {
            true => (check_judge_start_chip(&bytes)?, check_judge_vitisai(&bytes)?),
            false => (ModelComputeUnit::NeuralEngine, None),
        };
        let cross_encoder_v2 = match (&files, max_tokens) {
            (Some(files), Some(max_tokens)) if manifest.architecture == CROSS_ENCODER_V2_ARCHITECTURE => {
                Some(cross_encoder_v2_head(&manifest, max_tokens, files)?)
            }
            _ => None,
        };
        verify_files(directory, &manifest.files_sha256)?;
        let stub_table = match files {
            None => {
                let table = std::fs::read(directory.join(STUB_JUDGE_TABLE_NAME))
                    .map_err(|_| invalid("stub judge table is unreadable"))?;
                if manifest.files_sha256.get(STUB_JUDGE_TABLE_NAME) != Some(&sha256(&table)) {
                    return Err(invalid("judge package file hash differs"));
                }
                Some(table)
            }
            Some(_) => None,
        };
        if let Some(files) = &files {
            check_model_files(directory, &manifest.architecture, files)?;
        }
        let loader = FactJudgeLoader { directory: directory.to_path_buf(), architecture: manifest.architecture.clone(),
            files, max_tokens, files_sha256: manifest.files_sha256.clone(), stub_table, cross_encoder_v2, start, vitisai };
        let judge: Arc<dyn FactJudge> = match loader.files {
            None => loader.load().map_err(super::cross_encoder_walk_failure::cross_encoder_walk_failure)?,
            Some(_) => Arc::new(LazyFactJudge { loader: loader.clone(), loaded: crate::kept_load::KeptLoad::new() }),
        };
        Ok(Self {
            architecture: manifest.architecture,
            runtime: manifest.runtime,
            prompt_format: manifest.prompt_format,
            template_sha256: manifest.template_sha256,
            identity: sha256(&bytes),
            directory: directory.to_path_buf(),
            files_sha256: manifest.files_sha256,
            judge,
            loader,
            defaults,
        })
    }
}
