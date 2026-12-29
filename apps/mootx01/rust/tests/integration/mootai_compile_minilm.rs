use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

#[test]
fn mootai_compile_minilm() {
    let mut failures = Vec::new();
    for scenario in ["without runtime", "live"] {
        let scratch = TempDir::new().expect("create scratch directory");
        let home = scratch.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let directory = if scenario == "live" {
            match (std::env::var_os("MOOT_ONNX_ENCODER_ASSETS"), std::env::var_os("ORT_DYLIB_PATH")) {
                (Some(root), Some(_)) => {
                    let directory = PathBuf::from(root).join("minilm-l6-v2-w60");
                    if !directory.is_dir() {
                        eprintln!("live: MiniLM model absent; did not run");
                        continue;
                    }
                    directory
                }
                _ => {
                    eprintln!("live: MOOT_ONNX_ENCODER_ASSETS or ORT_DYLIB_PATH unset; did not run");
                    continue;
                }
            }
        } else {
            let directory = scratch.path().join("minilm-l6-v2-w60");
            let graphs = directory.join("MiniLM-L6-v2");
            fs::create_dir_all(&graphs).unwrap();
            fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/encoder-models/vocab/vocab.txt"),
                directory.join("vocab.txt")).unwrap();
            for file in ["MiniLM-L6-v2-r1_l128.onnx", "MiniLM-L6-v2.weights"] {
                fs::write(graphs.join(file), b"placeholder").unwrap();
            }
            directory
        };
        let mut command = Command::new(env!("CARGO_BIN_EXE_mootai"));
        command.arg("compile").arg(&directory).args(["--unit", "cpu"])
            .env("HOME", &home).env("XDG_DATA_HOME", home.join("data"))
            .env("LOCALAPPDATA", home.join("AppData/Local")).env("USERPROFILE", &home);
        if scenario == "without runtime" {
            command.env_remove("ORT_DYLIB_PATH");
        }
        let output = command.output().expect("run mootai");
        let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
        let line = stdout.lines().last().unwrap_or("");
        let expected: &[&str] = if scenario == "live" {
            &[
                "minilm-l6-v2-w60 on cpu: compiled",
                "minilm-l6-v2-w60 on cpu: already compiled",
                "minilm-l6-v2-w60 on cpu: nothing to compile",
            ]
        } else {
            &["minilm-l6-v2-w60 on cpu: failed, encoder model unavailable: no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH"]
        };
        if !output.status.success() || !expected.contains(&line) {
            failures.push(format!("{scenario}: status {}, expected {expected:?}, stdout {stdout:?}", output.status));
        } else {
            eprintln!("{scenario}: passed");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
