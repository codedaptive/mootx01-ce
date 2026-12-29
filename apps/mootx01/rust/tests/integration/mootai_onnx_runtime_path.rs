#![cfg(unix)]

use corpus_kit_providers::hosting::SPAN_ENCODER_MODEL_ID;
use model_runtime_kit::protocol::{read_frame_or_eof, write_frame, EncodeRequest, WorkerRequest, WorkerResponse};
use model_runtime_kit::HostedTextKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

struct Scratch {
    _tree: TempDir,
    root: PathBuf,
    home: PathBuf,
    data: PathBuf,
    model: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let tree = TempDir::new().expect("create scratch directory");
        let root = std::fs::canonicalize(tree.path()).expect("canonicalize scratch directory");
        let home = root.join("home");
        let data = root.join("data");
        let model = root.join("model");
        let graphs = model.join("ArcticEmbedS");
        std::fs::create_dir_all(&home).expect("create HOME");
        std::fs::create_dir_all(&data).expect("create XDG_DATA_HOME");
        std::fs::create_dir_all(&graphs).expect("create graph directory");
        for file in ["config.json", "tokenizer.json", "model.safetensors"] {
            std::fs::write(model.join(file), b"placeholder").expect("write model placeholder");
        }
        std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/encoder-models/vocab/vocab.txt"),
            model.join("vocab.txt")).expect("copy vocabulary");
        for file in ["ArcticEmbedS-r1_l128.onnx", "ArcticEmbedS.weights"] {
            std::fs::write(graphs.join(file), b"placeholder").expect("write graph placeholder");
        }
        Self { _tree: tree, root, home, data, model }
    }

    fn configure(&self, library: &Path) {
        // Both macOS and Linux select XDG_DATA_HOME for this directory.
        let configuration = moot_product_identity::storage::configuration_directory_from(
            self.home.clone(), |name| (name == "XDG_DATA_HOME").then(|| self.data.to_string_lossy().into_owned()));
        std::fs::create_dir_all(&configuration).expect("create configuration directory");
        let settings = serde_json::json!({"recall_compression": {
            "enabled": false, "ort_library": library
        }});
        std::fs::write(configuration.join("config.json"), settings.to_string()).expect("write settings");
    }

    fn answer(&self) -> WorkerResponse {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mootai"));
        command.args(["serve", "--span-encoder"]).arg(&self.model)
            .env("HOME", &self.home).env("XDG_DATA_HOME", &self.data)
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("TMPDIR", &self.root).env_remove("ORT_DYLIB_PATH")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("MOOTX01_") {
                command.env_remove(key);
            }
        }
        let mut child = command.spawn().expect("spawn mootai");
        let mut input = child.stdin.take().expect("child stdin");
        let request = WorkerRequest {
            encode: Some(EncodeRequest { model: SPAN_ENCODER_MODEL_ID.into(),
                text_kind: HostedTextKind::Span, texts: vec!["A sample span.".into()] }),
            ..WorkerRequest::empty(1)
        };
        write_frame(&mut input, &request).expect("write encode frame");
        drop(input);
        let mut output = child.stdout.take().expect("child stdout");
        let reader = std::thread::spawn(move || read_frame_or_eof::<WorkerResponse>(&mut output));
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            if let Some(status) = child.try_wait().expect("poll child") {
                assert!(status.success(), "mootai exited with {status}");
                break;
            }
            if Instant::now() >= deadline {
                child.kill().expect("kill timed out child");
                child.wait().expect("reap timed out child");
                panic!("mootai did not exit before the deadline");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let response = reader.join().expect("join response reader").expect("read response frame")
            .expect("child answered before EOF");
        assert_eq!(response.request_id, 1);
        response
    }
}

#[test]
fn mootai_serve_records_the_configured_ort_library_before_it_answers() {
    let scratch = Scratch::new();
    let library = scratch.root.join("ort/libonnxruntime.dylib");
    scratch.configure(&library);
    let error = scratch.answer().error.expect("encode must report the missing library");
    assert!(error.contains(&format!("ONNX Runtime library not found at {}", library.display())), "{error}");
    assert!(!error.contains("no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH"), "{error}");
}

#[test]
fn mootai_serve_with_no_ort_library_records_nothing() {
    let scratch = Scratch::new();
    let error = scratch.answer().error.expect("encode must report the missing library");
    assert!(error.contains("no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH"), "{error}");
}
