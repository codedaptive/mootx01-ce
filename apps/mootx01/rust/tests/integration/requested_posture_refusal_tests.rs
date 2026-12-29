#![cfg(unix)]

#[path = "../support/run_bounded.rs"]
mod run_bounded;
#[path = "../support/scratch.rs"]
mod scratch;

use std::fs;
use run_bounded::run_bounded;
use scratch::ScratchDir;

fn require(declaration: Option<&str>, non_plaintext: bool, refusal: Option<&str>) {
    let root = ScratchDir::new("requested-posture");
    fs::create_dir_all(root.join("home")).unwrap();
    fs::create_dir_all(root.join("data")).unwrap();
    let create: &[&str] = if non_plaintext {
        &["db", "create", "posture", "--no-sensitive-tiers"]
    } else {
        &["db", "create", "posture", "--no-encrypt", "--no-sensitive-tiers"]
    };
    let (status, stdout, stderr) = run_bounded(&root, create, false);
    assert_eq!(status.code(), Some(0), "fixture: {stdout}\n{stderr}");
    let estate = root.join("data/mootx01/databases/posture");
    let manifest = estate.join("estate.json");
    match declaration {
        Some(value) => {
            let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
            json["encryption"] = value.into();
            fs::write(&manifest, serde_json::to_vec(&json).unwrap()).unwrap();
        }
        None => fs::remove_file(&manifest).unwrap(),
    }
    if non_plaintext {
        fs::write(estate.join("estate.sqlite"), b"not a plaintext SQLite database").unwrap();
    }
    let database = estate.join("estate.sqlite");
    let database_before = fs::read(&database).unwrap();
    let manifest_before = fs::read(&manifest).ok();
    let (status, _, stderr) = run_bounded(&root, &["drain", "--db", "posture"], false);
    match refusal {
        Some(line) => {
            assert_eq!(status.code(), Some(1), "{stderr}");
            let line = line.replace("{database}", &database.display().to_string());
            assert!(stderr.lines().any(|actual| actual == line), "{stderr}");
            assert_eq!(fs::read(&database).unwrap(), database_before);
            assert_eq!(fs::read(&manifest).ok(), manifest_before);
        }
        None => assert_eq!(status.code(), Some(0), "{stderr}"),
    }
}

macro_rules! row {
    ($name:ident, $declaration:expr, $non_plaintext:expr, $refusal:expr) => {
        #[test]
        fn $name() { require($declaration, $non_plaintext, $refusal); }
    };
}

row!(encrypted_on_plaintext, Some("encrypted"), false, Some("mootx01 drain: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."));
row!(plaintext_on_non_plaintext, Some("plaintext"), true, Some("mootx01 drain: estate encryption posture unavailable: the estate file at {database} is encrypted, but its manifest declares plaintext. Nothing was opened, created or written. Run mootx01 upgrade to record the estate's encrypted posture in its manifest."));
row!(plaintext_on_plaintext, Some("plaintext"), false, None);
row!(no_declaration, None, false, None);
