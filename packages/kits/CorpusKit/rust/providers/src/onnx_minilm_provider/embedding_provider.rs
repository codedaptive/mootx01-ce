use std::fmt::Display;

use engram_lib::Engram;
use substrate_ml::float_simhash;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use super::OnnxMiniLMProvider;

fn failed(detail: impl Display) -> SynapseKitError {
    SynapseKitError::EmbeddingFailed(format!("{}: {detail}", OnnxMiniLMProvider::MODEL_ID))
}

fn checked(row: Vec<f32>) -> Result<Vec<f32>, SynapseKitError> {
    if row.len() == OnnxMiniLMProvider::DIMENSION {
        return Ok(row);
    }
    Err(failed(format!(
        "pooled vector has {} floats, expected {}",
        row.len(),
        OnnxMiniLMProvider::DIMENSION
    )))
}

fn projected(pooled: &[f32]) -> Engram {
    float_simhash::project(pooled, OnnxMiniLMProvider::PROJECTION_SEED)
}

impl OnnxMiniLMProvider {
    fn pooled(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, SynapseKitError> {
        let rows = self.inference.pooled_batch(texts).map_err(failed)?;
        if rows.len() != texts.len() {
            return Err(failed(format!("{} pooled rows for {} texts", rows.len(), texts.len())));
        }
        rows.into_iter().map(checked).collect()
    }

    fn pooled_one(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        self.pooled(&[text])?.pop().ok_or_else(|| failed("no pooled row"))
    }
}

impl EmbeddingProvider for OnnxMiniLMProvider {
    fn model_id(&self) -> &str {
        Self::MODEL_ID
    }

    fn model_version(&self) -> &str {
        Self::MODEL_VERSION
    }

    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        if text.is_empty() {
            return Ok(Engram::ZERO);
        }
        Ok(projected(&self.pooled_one(text)?))
    }

    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        self.pooled_one(text)
    }

    fn embed_pair(&self, text: &str) -> Result<(Engram, Vec<f32>), SynapseKitError> {
        if text.is_empty() {
            return Ok((Engram::ZERO, Vec::new()));
        }
        let pooled = self.pooled_one(text)?;
        Ok((projected(&pooled), pooled))
    }

    fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Engram>, SynapseKitError> {
        let (slots, live): (Vec<usize>, Vec<&str>) =
            texts.iter().copied().enumerate().filter(|(_, text)| !text.is_empty()).unzip();
        let mut engrams = vec![Engram::ZERO; texts.len()];
        if live.is_empty() {
            return Ok(engrams);
        }
        for (slot, row) in slots.into_iter().zip(self.pooled(&live)?) {
            engrams[slot] = projected(&row);
        }
        Ok(engrams)
    }
}
