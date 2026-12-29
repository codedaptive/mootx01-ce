use fact_extraction_kit::{FactExtractionError, FactJudgment, FactSourceAccess};
use model_runtime_kit::{ModelComputeUnit, ModelPlacements};
use fact_extraction_kit_providers::fact_judge_runtime;
use fact_extraction_kit_providers::cross_encoder_judge::{CrossEncoderJudge, CrossEncoderScorer, CrossEncoderTokenizer};
use fact_extraction_kit_providers::cross_encoder_judge_text::{pack_chunks, split_sentences, CrossEncoderPromptFormat};
use fact_extraction_kit_providers::FactJudgePackage;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const V23_COREAI: &str = "a4c2502205a178bed7ba6d97c4f6e69ea7ad55baa2d550f1266f8d2fe61f0faf";
const V30_COREAI: &str = "9a45b79c361e3353908f6d1136224563df73db04873d846d543f6c9c89a75b68";
const V23_ONNX: &str = "dc52497b8bce46969066f5d83fa0a5b85327e18da7d50d8435b89946c074cc26";
const V23_FP16_ONNX: &str = "34d9e7a1af33128895a981c3aec308f129a8d06be61c6a7f6fdacb3c8d8938e0";
const V23_FP16_MODEL: &str = "c57341a269b5891fe6c16d68ae22fc0c3129232921a8dca9462fd54147713efb";
const V30_ONNX: &str = "703e99039b1a088fff722b07f870224384c13be869bbf58f34b3ea942c3f61ec";
const EDGES: &str = "4c74bbe3c9b67c97bf9edbba8e9b4e4c367d8df708551b904c9f4b4bd47309cc";
const SELECTOR: &str = "951be323c25a741a36792f487226e214dc23903cba122a5a70a3f78c5757673a";

#[derive(Deserialize)]
struct Chunk { text: String, input_ids: Vec<u32> }
#[derive(Deserialize)]
struct Row { row_id: String, text: String, claim: String, over_limit: bool, chunks: Vec<Chunk>, p_true: Option<f64> }
#[derive(Deserialize)]
struct Vectors { cases: Vec<Row>, extra_cases: Vec<Row> }
#[derive(Deserialize)]
struct Packing { text: String, sentences: Vec<String>, chunks: Vec<String> }
#[derive(Deserialize)]
struct Edges { packing: Vec<Packing> }

fn conformance() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance") }
fn digest(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn fixture(name: &str) -> Vec<u8> { std::fs::read(conformance().join(name)).unwrap() }
fn vectors(bytes: &[u8]) -> Vectors { serde_json::from_slice(bytes).unwrap() }
use super::assert_model_pin::assert_model_pin;
use crate::env_path::env_path;
use crate::lab_folder::lab_folder;
use crate::judge_candidate::judge_candidate as candidate;
use crate::onnx_judge_fixture::judge_placement_lock;
fn check_ids(v: &Vectors, tokenizer: &CrossEncoderTokenizer) {
    assert_eq!(v.cases.len(), 20);
    assert_eq!(v.extra_cases.len(), 4);
    for row in v.cases.iter().chain(&v.extra_cases) {
        if row.over_limit {
            assert_eq!(row.row_id, "extra:claim-over-limit");
            assert!(row.chunks.is_empty());
            continue;
        }
        let chunks = pack_chunks(&split_sentences(&row.text, CrossEncoderPromptFormat::ChunkmaxV2), 400, |s| tokenizer.encode(s).len());
        assert_eq!(chunks, row.chunks.iter().map(|c| c.text.clone()).collect::<Vec<_>>(), "{}", row.row_id);
        for (text, expected) in chunks.iter().zip(&row.chunks) {
            assert_eq!(tokenizer.pair_ids(text, &row.claim, 512), expected.input_ids, "{}", row.row_id);
        }
    }
}

#[test]
fn rc_fixture_sha256_pins() {
    for (name, expected) in [
        ("cross_encoder_judge_j_v23_int4_coreai.json", V23_COREAI),
        ("cross_encoder_judge_j_v30_int4_coreai.json", V30_COREAI),
        ("cross_encoder_judge_j_v23_int4_onnx.json", V23_ONNX),
        ("cross_encoder_judge_j_v30_int4_onnx.json", V30_ONNX),
        ("cross_encoder_tokenizer_edges_v2.json", EDGES),
    ] { assert_eq!(digest(&fixture(name)), expected, "{name}"); }
}

#[test]
fn rc_v23_coreai_chunks_and_pair_ids() {
    let t = CrossEncoderTokenizer::load(&conformance().join("cross_encoder_tokenizer_v1.json")).unwrap();
    check_ids(&vectors(&fixture("cross_encoder_judge_j_v23_int4_coreai.json")), &t);
}

#[test]
fn rc_v23_onnx_chunks_and_pair_ids() {
    let t = CrossEncoderTokenizer::load(&conformance().join("cross_encoder_tokenizer_v1.json")).unwrap();
    check_ids(&vectors(&fixture("cross_encoder_judge_j_v23_int4_onnx.json")), &t);
}

struct NoScores(std::sync::atomic::AtomicUsize);
impl CrossEncoderScorer for NoScores {
    fn p_true(&self, _: &[i64], _: &[i64]) -> Result<f64, FactExtractionError> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(0.5)
    }
}

#[test]
fn rc_v23_over_limit_vectors_are_refused_before_scoring() {
    for name in ["cross_encoder_judge_j_v23_int4_coreai.json", "cross_encoder_judge_j_v23_int4_onnx.json"] {
        let v = vectors(&fixture(name));
        let row = v.extra_cases.iter().find(|r| r.row_id == "extra:claim-over-limit").unwrap();
        assert!(row.over_limit);
        let t = CrossEncoderTokenizer::load(&conformance().join("cross_encoder_tokenizer_v1.json")).unwrap();
        let scorer = std::sync::Arc::new(NoScores(std::sync::atomic::AtomicUsize::new(0)));
        let judge = CrossEncoderJudge::new(t, scorer.clone(), 512);
        assert!(matches!(judge.score(&candidate(&row.claim), &row.text), Err(FactExtractionError::InferenceFailed(reason)) if reason == "cross-encoder judge: claim is 873 tokens with the pair's specials, leaving no premise token in the package's max_tokens 512"));
        assert_eq!(scorer.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    }
}

#[test]
fn rc_v2_edges_sentences_and_chunks() {
    let t = CrossEncoderTokenizer::load(&conformance().join("cross_encoder_tokenizer_v1.json")).unwrap();
    let edges: Edges = serde_json::from_slice(&fixture("cross_encoder_tokenizer_edges_v2.json")).unwrap();
    assert_eq!(edges.packing.len(), 16);
    for row in edges.packing {
        let sentences = split_sentences(&row.text, CrossEncoderPromptFormat::ChunkmaxV2);
        assert_eq!(sentences, row.sentences, "{:?}", row.text);
        assert_eq!(pack_chunks(&sentences, 400, |s| t.encode(s).len()), row.chunks, "{:?}", row.text);
    }
}

#[test]
fn rc_v30_package_tokenizer_vectors() {
    let (folder, package_pin) = if let Some(folder) = env_path("MOOT_CROSS_ENCODER_JUDGE_V30_ONNX") {
        (folder, V30_ONNX)
    } else if let Some(folder) = env_path("MOOT_CROSS_ENCODER_JUDGE_V30_COREAI") {
        (folder, V30_COREAI)
    } else { return };
    match folder.file_name().and_then(lab_folder) {
        Some(lab) => assert_eq!(digest(&std::fs::read(lab.join("reference_vectors.json")).unwrap()), package_pin),
        None => println!("MOOT_JUDGE_LAB_DIR is unset or empty: judge lab evidence check skipped"),
    }
    assert_eq!(digest(&std::fs::read(folder.join("tokenizer.json")).unwrap()), "16bc360fea67998f41b10a14cecde089ee5be25d2bfe0de993f60a2eb5b8b47e");
    let t = CrossEncoderTokenizer::load(&folder.join("tokenizer.json")).unwrap();
    for (name, pin) in [
        ("cross_encoder_judge_j_v30_int4_coreai.json", V30_COREAI),
        ("cross_encoder_judge_j_v30_int4_onnx.json", V30_ONNX),
    ] {
        let bytes = fixture(name);
        assert_eq!(digest(&bytes), pin);
        check_ids(&vectors(&bytes), &t);
    }
}

#[test]
fn rc_v23_onnx_package_scores_twice_and_records_its_placement() {
    let Some(folder) = env_path("MOOT_CROSS_ENCODER_JUDGE_V23_ONNX") else { return };
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("judge_manifest.json")).unwrap()).unwrap();
    let (pin, cases) = match manifest["asset_sha256"].as_str() {
        Some(V23_FP16_MODEL) => {
            assert_model_pin(&folder, V23_FP16_MODEL);
            (V23_FP16_ONNX, None)
        }
        _ => (V23_ONNX, Some("cross_encoder_judge_j_v23_int4_onnx.json")),
    };
    score_onnx_package("MOOT_CROSS_ENCODER_JUDGE_V23_ONNX", Some(pin), cases, Some(873));
}

#[test]
fn rc_v30_onnx_package_scores_twice_and_records_its_placement() {
    score_onnx_package("MOOT_CROSS_ENCODER_JUDGE_V30_ONNX", Some(V30_ONNX), Some("cross_encoder_judge_j_v30_int4_onnx.json"), None);
}

#[test]
fn rc_v24_fp16_onnx_package_scores_twice_and_records_its_placement() {
    let Some(folder) = env_path("MOOT_CROSS_ENCODER_JUDGE_V24_ONNX") else { return };
    assert_model_pin(&folder, "692e20f7cf1715e0d78afc9ec4dc62a283f63fbb3349429135da6f5b290a2077");
    score_onnx_package("MOOT_CROSS_ENCODER_JUDGE_V24_ONNX", None, None, None);
}

fn score_onnx_package(variable: &str, pin: Option<&str>, cases: Option<&str>, over_limit_tokens: Option<usize>) {
    let Some(folder) = env_path(variable) else { return };
    let _held = judge_placement_lock();
    assert!(env_path("ORT_DYLIB_PATH").is_some(), "ORT_DYLIB_PATH must be set for the ONNX package");
    let package = FactJudgePackage::load(&folder, SELECTOR).unwrap();
    let compiled = fact_judge_runtime::compile_judge(&package, SELECTOR, &[ModelComputeUnit::NeuralEngine], |_, _| {});
    println!("cross-encoder judge compile={compiled:?} package={variable}");
    let bytes = match (folder.file_name().and_then(lab_folder), cases) {
        (Some(lab), _) => std::fs::read(lab.join("reference_vectors.json")).unwrap(),
        (None, Some(name)) => fixture(name),
        (None, None) => {
            println!("MOOT_JUDGE_LAB_DIR is unset or empty: judge lab evidence check skipped");
            return;
        }
    };
    if let Some(pin) = pin { assert_eq!(digest(&bytes), pin); }
    let v = vectors(&bytes);
    let mut placement = None;
    for row in v.cases.iter().chain(&v.extra_cases) {
        let score = || package.judge.judge(&candidate(&row.claim), &row.text, &FactSourceAccess::LOCAL_ONLY);
        if row.over_limit {
            assert_eq!(row.row_id, "extra:claim-over-limit");
            match score() {
                Err(FactExtractionError::InferenceFailed(reason)) => {
                    assert!(reason.starts_with("cross-encoder judge: claim is "));
                    assert!(reason.ends_with(" tokens with the pair's specials, leaving no premise token in the package's max_tokens 512"));
                    if let Some(tokens) = over_limit_tokens {
                        assert_eq!(reason, format!("cross-encoder judge: claim is {tokens} tokens with the pair's specials, leaving no premise token in the package's max_tokens 512"));
                    }
                }
                other => panic!("{}: {other:?}", row.row_id),
            }
            println!("{} first=not-scored second=not-scored reference=none |diff|=n/a package={variable}", row.row_id);
            continue;
        }
        let unpack = |value| match value {
            Ok(FactJudgment::Local { confidence }) => confidence,
            other => panic!("{}: {other:?}", row.row_id),
        };
        let first = unpack(score());
        let second = unpack(score());
        placement.get_or_insert_with(|| ModelPlacements::shared().all().into_iter().find(|p| p.model == "cross-encoder judge").expect("judge placement"));
        let expected = row.p_true.unwrap();
        println!("{} first={first} second={second} reference={expected} |diff|={} package={variable}", row.row_id, (first - expected).abs());
        assert_eq!(first, second, "{}: first={first:?}, second={second:?}", row.row_id);
        assert!((first - expected).abs() <= 0.01, "{}: first={first:?}, second={second:?}, expected={expected:?}", row.row_id);
    }
    let placement = placement.expect("judge placement");
    println!("cross-encoder judge loaded_on={}", placement.unit.as_str());
    if let Some(reason) = &placement.fallback_reason { println!("cross-encoder judge fallback_reason={reason}"); }
    assert_eq!(placement.requested_unit, ModelComputeUnit::NeuralEngine);
    assert_eq!(placement.fallback_reason.is_some(), placement.unit != ModelComputeUnit::NeuralEngine, "{placement:?}");
}
