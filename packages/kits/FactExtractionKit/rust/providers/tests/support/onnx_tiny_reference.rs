use crate::env_path::env_path;
use crate::npz::{read_npz, NpyArray};
use std::path::{Path, PathBuf};

pub struct Reference {
    pub path: PathBuf,
    pub prompt: Vec<u32>,
    pub tokens: Vec<u32>,
}

impl Reference {
    pub fn continuation(&self) -> Vec<u32> {
        self.tokens[..self.tokens.len() - 1].to_vec()
    }
}

pub fn package_or_skip() -> Option<PathBuf> {
    let package = env_path("MOOT_NUEXTRACT_ONNX_TINY");
    if package.is_none() {
        println!("skip onnx-tiny-live: MOOT_NUEXTRACT_ONNX_TINY is unset or empty");
    }
    package
}

pub fn prefill_tokens(package: &Path) -> usize {
    let receipt: serde_json::Value =
        serde_json::from_slice(&std::fs::read(package.join("export-receipt.json")).unwrap()).unwrap();
    usize::try_from(receipt["prefill_tokens"].as_u64().unwrap()).unwrap()
}

pub fn member<'a>(members: &'a [(String, NpyArray)], name: &str) -> &'a NpyArray {
    members.iter().find(|(member, _)| member == name).map(|(_, array)| array).unwrap_or_else(|| panic!("no {name}"))
}

fn ids(array: &NpyArray) -> Vec<u32> {
    array.i32s().unwrap().into_iter().map(|id| u32::try_from(id).unwrap()).collect()
}

pub fn references(package: &Path) -> Vec<Reference> {
    let folder = package.join("../reference");
    let mut numbered: Vec<(usize, PathBuf)> = std::fs::read_dir(&folder).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?;
            let number = name.strip_prefix("ref-")?.strip_suffix(".npz")?.parse().ok()?;
            Some((number, path))
        })
        .collect();
    numbered.sort();
    assert!(!numbered.is_empty(), "no ref-*.npz in {}", folder.display());
    numbered.into_iter().map(|(_, path)| {
        let members = read_npz(&path).unwrap();
        let tokens = ids(member(&members, "tokens.npy"));
        let logits = member(&members, "logits.npy");
        assert_eq!(logits.shape.first(), Some(&tokens.len()), "{}: one logits row per token", path.display());
        Reference { prompt: ids(member(&members, "ids.npy")), tokens, path }
    }).collect()
}

pub fn sequences(references: &[Reference]) -> Vec<(Vec<u32>, Vec<u32>)> {
    references.iter().map(|reference| (reference.prompt.clone(), reference.continuation())).collect()
}

pub fn probability_difference(engine: &[f32], reference: &[f32]) -> f64 {
    softmax(engine).iter().zip(softmax(reference)).map(|(left, right)| (left - right).abs()).fold(0.0, f64::max)
}

fn softmax(logits: &[f32]) -> Vec<f64> {
    let top = f64::from(logits.iter().copied().fold(f32::NEG_INFINITY, f32::max));
    let exps: Vec<f64> = logits.iter().map(|&logit| (f64::from(logit) - top).exp()).collect();
    let total: f64 = exps.iter().sum();
    exps.into_iter().map(|value| value / total).collect()
}

pub fn top_token(logits: &[f32]) -> usize {
    logits.iter().enumerate().fold(0, |best, (index, &logit)| if logit > logits[best] { index } else { best })
}
