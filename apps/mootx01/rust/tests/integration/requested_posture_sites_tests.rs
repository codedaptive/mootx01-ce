#![cfg(unix)]

#[path = "../support/run_bounded.rs"]
mod run_bounded;
#[path = "../support/scratch.rs"]
mod scratch;

use std::fs;
use run_bounded::run_bounded;
use scratch::ScratchDir;

fn require(args: &[&str], expected: &str) {
    let root = ScratchDir::new("requested-posture-sites");
    fs::create_dir_all(root.join("home")).unwrap();
    fs::create_dir_all(root.join("data")).unwrap();
    let (status, stdout, stderr) = run_bounded(&root,
        &["db", "create", "posture", "--no-encrypt", "--no-sensitive-tiers"], false);
    assert_eq!(status.code(), Some(0), "fixture: {stdout}\n{stderr}");
    let (status, stdout, stderr) = run_bounded(&root, &["db", "open", "posture"], false);
    assert_eq!(status.code(), Some(0), "fixture: {stdout}\n{stderr}");
    let estate = root.join("data/mootx01/databases/posture");
    let manifest = estate.join("estate.json");
    let database = estate.join("estate.sqlite");
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    json["encryption"] = "encrypted".into();
    fs::write(&manifest, serde_json::to_vec(&json).unwrap()).unwrap();
    let database_before = fs::read(&database).unwrap();
    let manifest_before = fs::read(&manifest).unwrap();
    let (status, _, stderr) = run_bounded(&root, &args, false);
    assert_eq!(status.code(), Some(1), "{args:?}: {stderr}");
    assert_eq!(stderr.lines().filter(|line| *line == expected).count(), 1, "{args:?}: {stderr}");
    assert_eq!(fs::read(database).unwrap(), database_before, "{args:?}");
    assert_eq!(fs::read(manifest).unwrap(), manifest_before, "{args:?}");
}

macro_rules! row {
    ($name:ident, $args:expr, $expected:expr) => {
        #[test]
        fn $name() { require($args, $expected); }
    };
}

row!(serve, &["serve", "--db", "posture"], "mootx01 serve: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(dream, &["dream", "--db", "posture"], "mootx01 dream: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(reindex, &["reindex", "--lane", "keyword", "--db", "posture"], "mootx01 reindex: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(preference, &["preference", "get", "fact-extraction", "--db", "posture"], "mootx01 preference: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(status, &["status"], "mootx01 status: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(parity_facts_floor, &["facts", "floor", "--db", "posture"], "mootx01 facts: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(parity_jev_judge, &["jev-judge", "--db", "posture"], "mootx01 jev-judge: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(parity_recall_effort, &["recall-effort", "low", "--db", "posture"], "mootx01 recall-effort: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
row!(parity_candidate_pick, &["candidate-pick", "score", "--db", "posture"], "mootx01 candidate-pick: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.");
