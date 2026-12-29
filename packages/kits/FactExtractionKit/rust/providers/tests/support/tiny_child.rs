use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use fact_extraction_kit::FactWorkBudget;
use fact_extraction_kit_providers::{MootAINuExtractClient, NuExtractWorkerConfig};
use model_runtime_kit::mootai_child::{MootAIChild, MootAIChildLimits};
use model_runtime_kit::protocol::{write_frame, WorkerResponse};

const NEXT: &str = r#"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); [ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) of="$0/request.json" 2>/dev/null; }; "#;

pub(super) fn child(root: &Path, script: &str) -> MootAIChild {
    MootAIChild::new("/bin/sh", vec!["-c".into(), format!("{NEXT}{script}").into(), root.into()],
        MootAIChildLimits::default(), None).unwrap()
}

pub(super) fn client(root: &Path, child: &MootAIChild, timeout: Duration) -> MootAINuExtractClient {
    let package = root.join("tiny");
    std::fs::create_dir_all(&package).unwrap();
    for name in ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data", "tokenizer.json"] {
        std::fs::write(package.join(name), b"{}").unwrap();
    }
    let tokenizer = package.join("tokenizer.json");
    MootAINuExtractClient::with_request_timeout(child.clone(),
        NuExtractWorkerConfig::tiny_v1_5(package, tokenizer, "test", 512), timeout).unwrap()
}

pub(super) fn frame(root: &Path, name: &str, response: WorkerResponse) {
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &response).unwrap();
    std::fs::write(root.join(name), bytes).unwrap();
}

pub(super) fn budget(deadline: Option<i64>) -> FactWorkBudget {
    FactWorkBudget { maximum_input_tokens: 64, maximum_chunks: 1, maximum_facts: 4,
        deadline_unix_milliseconds: deadline }
}

pub(super) fn never() -> AtomicBool { AtomicBool::new(false) }
