use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{env, fs, path::{Path, PathBuf}};
use tokenizers::Tokenizer;

#[derive(Deserialize)]
struct Fixture { cases: Vec<Case> }

#[derive(Deserialize)]
struct Case { name: String, text: String, ids: Vec<u32>, decoded: String }

#[derive(Serialize)]
struct ResultRow { name: String, ids: Vec<u32>, decoded: String }

fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}

fn cases() -> Vec<Case> {
    serde_json::from_slice::<Fixture>(&fs::read(directory().join("nuextract_qwen_parity_v1.json")).unwrap()).unwrap().cases
}

#[test]
fn nuextract_qwen_full_file_matches_fixture() {
    let Ok(path) = env::var("MOOTX01_NUEXTRACT_TOKENIZER") else { return };
    let tokenizer = Tokenizer::from_file(path).unwrap();
    let mut mismatch = false;
    let results: Vec<_> = cases().into_iter().map(|row| {
        let ids = tokenizer.encode(row.text.as_str(), false).unwrap().get_ids().to_vec();
        let decoded = tokenizer.decode(&ids, true).unwrap();
        mismatch |= ids != row.ids || decoded != row.decoded;
        ResultRow { name: row.name, ids, decoded }
    }).collect();
    if mismatch {
        panic!("PARITY_FIXTURE {}", serde_json::to_string(&results).unwrap());
    }
}

#[test]
fn nuextract_qwen_full_file_prompt_probe() {
    let (Ok(path), Ok(prompt_path)) = (env::var("MOOTX01_NUEXTRACT_TOKENIZER"),
        env::var("MOOTX01_NUEXTRACT_PARITY_PROMPT")) else { return };
    let tokenizer = Tokenizer::from_file(path).unwrap();
    let prompt = fs::read_to_string(prompt_path).unwrap();
    let ids = tokenizer.encode(prompt.as_str(), false).unwrap().get_ids().to_vec();
    let bytes: Vec<u8> = ids.iter().flat_map(|id| id.to_le_bytes()).collect();
    println!("PARITY_PROBE rust count {}", ids.len());
    for (index, chunk) in bytes.chunks(128).enumerate() {
        println!("PARITY_PROBE rust chunk {index} {:x}", Sha256::digest(chunk));
    }
    let whole = format!("{:x}", Sha256::digest(&bytes));
    println!("PARITY_PROBE rust whole {whole}");
    if let Ok(expected) = env::var("MOOTX01_NUEXTRACT_PARITY_EXPECT") {
        assert_eq!(format!("{}:{whole}", ids.len()), expected);
    }
}
