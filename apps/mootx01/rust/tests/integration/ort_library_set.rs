extern crate sqlcipher;

use std::fs;
use std::process::ExitCode;
use mootx01_cli::commands::models::run_ort_library;
use mootx01_cli::commands::ort_library::{set_ort_library, OrtLibraryOutcome};
use mootx01_cli::test_support::ScratchDir;
use serde_json::{json, Value};

#[test]
fn set_ort_library_cases() {
    let cases = [
        ("fresh", None, "file", Some(OrtLibraryOutcome::Written)),
        ("merge", Some("{\"fact_extraction\":{\"model\":\"keep\"},\"recall_compression\":{\"other\":42}}"), "file", Some(OrtLibraryOutcome::Written)),
        ("root kept", Some("{ \"recall_compression\": { \"ort_library\": null } }\n"), "file", Some(OrtLibraryOutcome::Kept)),
        ("profile kept", Some("{ \"recall_compression\": { \"profiles\": { \"x\": { \"ort_library\": \"user\" } } } }\n"), "file", Some(OrtLibraryOutcome::Kept)),
        ("missing", None, "missing", None),
        ("directory", None, "directory", None),
        #[cfg(unix)]
        ("symlink", None, "symlink", Some(OrtLibraryOutcome::Written)),
    ];
    for (name, initial, kind, expected) in cases {
        let root = ScratchDir::new("ort-set");
        let settings = root.join("settings");
        fs::create_dir_all(&settings).unwrap();
        let config = settings.join("config.json");
        if let Some(text) = initial { fs::write(&config, text).unwrap(); }
        let file = root.join("runtime.so");
        fs::write(&file, b"runtime").unwrap();
        let library = match kind {
            "missing" => root.join("missing"),
            "directory" => settings.clone(),
            #[cfg(unix)]
            "symlink" => {
                let link = root.join("link.so");
                std::os::unix::fs::symlink(&file, &link).unwrap();
                link
            }
            _ => file,
        };
        let result = set_ort_library(&settings, &library);
        match expected {
            None => {
                assert!(result.is_err(), "{name}: {result:?}");
                assert!(!config.exists(), "{name}");
            }
            Some(OrtLibraryOutcome::Kept) => {
                assert_eq!(result.unwrap(), OrtLibraryOutcome::Kept, "{name}");
                assert_eq!(fs::read(&config).unwrap(), initial.unwrap().as_bytes(), "{name}");
            }
            Some(OrtLibraryOutcome::Written) => {
                assert_eq!(result.unwrap(), OrtLibraryOutcome::Written, "{name}");
                let actual: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
                let expected = if name == "merge" {
                    json!({"fact_extraction":{"model":"keep"},"recall_compression":{"other":42,"ort_library":library.to_str().unwrap()}})
                } else {
                    json!({"recall_compression":{"ort_library":library.to_str().unwrap()}})
                };
                assert_eq!(actual, expected, "{name}");
            }
        }
    }
}

#[test]
fn run_ort_library_cases() {
    for (name, initial, kind, expected) in [
        ("written", None, "file", ExitCode::from(0)),
        ("kept", Some("{\"recall_compression\":{\"ort_library\":\"user\"}}"), "file", ExitCode::from(0)),
        ("missing", None, "missing", ExitCode::from(1)),
        ("directory", None, "directory", ExitCode::from(1)),
    ] {
        let root = ScratchDir::new("ort-run");
        let settings = root.join("settings");
        fs::create_dir_all(&settings).unwrap();
        if let Some(text) = initial { fs::write(settings.join("config.json"), text).unwrap(); }
        let file = root.join("runtime.so");
        fs::write(&file, b"runtime").unwrap();
        let library = match kind { "missing" => root.join("missing"), "directory" => settings.clone(), _ => file };
        assert_eq!(run_ort_library(&settings, &library), expected, "{name}");
    }
}
