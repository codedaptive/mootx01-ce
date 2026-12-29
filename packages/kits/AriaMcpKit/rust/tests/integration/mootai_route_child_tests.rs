// codechi:test rit
//! The product judge route through the installed mootai child, moved out of
//! the lib's `process_model_runtime::mootai_route_tests`: integration (S-629
//! item 2), because the product path launches a child process. The scenario
//! re-runs a copy of this test binary as the product executable, and the child
//! it installs is checked with `/bin/ps` and `/bin/kill -0`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use aria_mcp::child_launch_test_seams::ScratchDir;
use aria_mcp::process_model_runtime::judge_route_test_seams::{arctic_selector_runtime, fact_finders_runtime};
use aria_mcp::process_model_runtime::native_package_fixtures::{judge_package, write_tiny_package, PEAK};
use aria_mcp::process_model_runtime::{mootai_child, tiny_extractor};

#[cfg(all(feature="arctic-selector",unix))]
fn judge_process_alive(pid:u32)->bool {
    std::process::Command::new("/bin/kill").args(["-0",&pid.to_string()])
        .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .status().expect("query the fixture's OS process").success()
}

/// Cleans up the model fixture if the isolated scenario fails or times out.
#[cfg(all(feature="arctic-selector",unix))]
struct JudgeScenarioProcess {
    executable:PathBuf,
}

#[cfg(all(feature="arctic-selector",unix))]
impl Drop for JudgeScenarioProcess {
    fn drop(&mut self) {
        // On failure the process-wide OnceLock may still own the fixture.
        let evidence=self.executable.with_extension("process.json");
        if let Ok(bytes)=std::fs::read(evidence) {
            if let Ok(record)=serde_json::from_slice::<serde_json::Value>(&bytes) {
                if let Some(pid)=record["pid"].as_u64().and_then(|pid|u32::try_from(pid).ok()) {
                    let listing=std::process::Command::new("/bin/ps")
                        .args(["-p",&pid.to_string(),"-o","args="]).output();
                    // Do not signal a PID reused by an unrelated process.
                    if listing.is_ok_and(|output|String::from_utf8_lossy(&output.stdout)
                        .contains(self.executable.to_str().unwrap())) {
                        let _=std::process::Command::new("/bin/kill").args(["-KILL",&pid.to_string()])
                            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
                    }
                }
            }
        }
    }
}

/// The product judge activation registers its backend and uses `manager()`'s
/// ChildRoutedFactory. The installed child scores it, and releasing the last
/// model must end the OS process, not merely clear MootAIChild's state.
#[cfg(all(feature="arctic-selector",unix))]
#[test]
fn product_factory_routes_the_judge_to_the_child() {
    use fact_extraction_kit::{FactJudgeCandidate,FactJudgment,FactSourceAccess};
    use fact_extraction_kit_providers::{FactFinderPackage,FactFinderSelector,SelectedTinyFactExtractor};
    use std::{os::unix::fs::PermissionsExt,process::Command,time::Duration};
    const SCENARIO:&str="ARIA_MCP_PRODUCT_JUDGE_SCENARIO";
    const TEST:&str="mootai_route_child_tests::product_factory_routes_the_judge_to_the_child";
    const COPY:&str="aria-product-judge-test";

    if let Some(root)=std::env::var_os(SCENARIO) {
        let root=PathBuf::from(root);
        let current=std::env::current_exe().unwrap();
        assert_eq!(current,root.join(COPY),"the scenario must run in its private binary copy");
        assert!(mootai_child().is_none(),"the scenario starts with an uninstalled OnceLock");
        aria_mcp::runtime::configure_mootai_child_from_settings(Some(&root));
        let child=mootai_child().expect("the product installs the sibling mootai");

        let packages=root.join("packages");
        std::fs::create_dir(&packages).unwrap();
        let onnx_asset=packages.join("tiny");
        write_tiny_package(&onnx_asset,PEAK);
        let (selector,digest)=fact_finders_runtime::test_package(&packages);
        let package=FactFinderPackage::load(&selector,None).unwrap();
        let library=package.library.clone();
        let selector_backend=FactFinderSelector::new(package,Arc::new(|_,_,_| {
            panic!("scoring the judge must not run a finder")
        })).unwrap();
        let tiny=tiny_extractor(&onnx_asset,&onnx_asset.join("tokenizer.json"),"v","product-judge-tiny".into()).unwrap();
        let selected=SelectedTinyFactExtractor::new(tiny.spec().clone(),None,library,
            Arc::new(selector_backend),Arc::new(|_,_|panic!("scoring the judge must not run the Tiny")));
        let directory=judge_package(&packages,"judge",&digest,0.875);
        let package=arctic_selector_runtime::judge_package(&selector,Some(&directory)).unwrap();
        let extractor=arctic_selector_runtime::judged(selected,package,"product-judge",None).unwrap();
        let judge=extractor.judge().expect("product activation attaches the runtime judge");
        let candidate=FactJudgeCandidate { template:"age".into(),variant:None,
            fields:[("age".into(),"36".into())].into() };
        let scored=judge.judge(&candidate,"Ada Lovelace was 36 when she died.",&FactSourceAccess::LOCAL_ONLY).unwrap();
        assert_eq!(scored,FactJudgment::Local {confidence:0.875});
        assert!(child.child_launches()>=1,"the product factory must launch the installed child");

        let executable=moot_product_identity::installed_share::mootai_executable(&current);
        assert_eq!(executable,root.join("mootai"));
        let record:serde_json::Value=serde_json::from_slice(
            &std::fs::read(executable.with_extension("process.json")).unwrap()).unwrap();
        let pid=u32::try_from(record["pid"].as_u64().unwrap()).unwrap();
        assert_eq!(record["ppid"].as_u64(),Some(u64::from(std::process::id())));
        assert_eq!(record["executable"].as_str(),executable.to_str());
        assert_eq!(record["arguments"],serde_json::json!(["serve"]));
        assert!(judge_process_alive(pid),"the recorded PID must be an actual live OS process");
        let listing=Command::new("/bin/ps").args(["-p",&pid.to_string(),"-o","args="]).output().unwrap();
        assert!(listing.status.success());
        let arguments=String::from_utf8(listing.stdout).unwrap();
        assert!(arguments.split_whitespace().any(|arg|Some(arg)==executable.to_str()),"{arguments}");
        assert!(arguments.split_whitespace().any(|arg|arg=="serve"),"{arguments}");
        eprintln!("judge assertions: score=0.875 child_launches={} live_pid={pid} executable={} serve",
            child.child_launches(),executable.display());

        judge.release_model();
        // MootAIChild owns the OS child and its reaper; this test has only a
        // PID, not a wait handle or exit notification. The probe ends when the
        // PID is gone; the shared hang backstop bounds it.
        let deadline=Instant::now()+aria_mcp::build_serial::test_process::HANG_BACKSTOP;
        while judge_process_alive(pid) {
            assert!(Instant::now()<deadline,"the judge's OS process {pid} did not exit after release");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!child.is_running());
        eprintln!("judge assertions: released; OS process {pid} exited");
        return;
    }

    let fixture=ScratchDir::new("aria-product-judge-process");
    std::fs::create_dir_all(fixture.path()).unwrap();
    let root=fixture.canonical();
    let copy=root.join(COPY);
    // current_exe determines the installed sibling mootai path. The copy is
    // essential; its OnceLock child slot is read by the product model factory.
    std::fs::copy(std::env::current_exe().unwrap(),&copy).unwrap();
    let executable=root.join("mootai");
    // A framed-protocol stub, not a model download. It reads the activated
    // judge's table and checks the exact candidate received over the wire.
    std::fs::write(&executable,r#"#!/usr/bin/python3 -I
import json, os, struct, sys
assert sys.argv[1:] == ["serve"]
with open(os.path.splitext(__file__)[0] + ".process.json", "w") as evidence:
    json.dump({"pid": os.getpid(), "ppid": os.getppid(),
               "executable": os.path.realpath(__file__), "arguments": sys.argv[1:]}, evidence)
def read_exact(n):
    data = b""
    while len(data) < n:
        part = sys.stdin.buffer.read(n - len(data))
        if not part:
            assert not data
            return None
        data += part
    return data
loaded = None
while True:
    header = read_exact(4)
    if header is None:
        break
    size = struct.unpack(">I", header)[0]
    assert 0 < size <= 16 * 1024 * 1024
    request = json.loads(read_exact(size))
    assert request["protocolVersion"] == 6
    response = {"protocolVersion": 6, "requestId": request["requestId"]}
    if "classifierLoad" in request:
        load = request["classifierLoad"]
        descriptor = load["descriptor"]
        assert descriptor["architecture"] == "stub-judge-v1"
        table_path = next(asset["path"] for asset in descriptor["assets"] if asset["name"] == "judge/stub_judge_table.json")
        with open(os.path.join(os.path.dirname(table_path), "judge_manifest.json")) as manifest:
            assert load["judgeTemplateSha256"] == json.load(manifest)["template_sha256"]
        with open(table_path) as table:
            confidence = json.load(table)["default_confidence"]
        loaded = descriptor["packageID"]
        response["acknowledgedPackageId"] = loaded
    elif "classify" in request:
        classify = request["classify"]
        assert loaded is not None and classify["packageId"] == loaded
        assert classify["taskRecipe"] == "fact-judge-score-v1"
        assert json.loads(classify["text"]) == {"template": "age", "fields": {"age": "36"},
                                                "spanText": "Ada Lovelace was 36 when she died."}
        response["classification"] = {"scores": [{"labelId": "true", "value": confidence}],
                                       "coveredLabels": 1, "truncated": False}
    else:
        raise AssertionError("unexpected fixture request: " + repr(request))
    body = json.dumps(response).encode()
    sys.stdout.buffer.write(struct.pack(">I", len(body)) + body)
    sys.stdout.buffer.flush()
"#).unwrap();
    std::fs::set_permissions(&executable,std::fs::Permissions::from_mode(0o700)).unwrap();
    let _fixture_process=JudgeScenarioProcess {executable};
    let output=aria_mcp::build_serial::test_process::run_test_child(
        Command::new(&copy).args(["--exact",TEST,"--nocapture","--test-threads=1"])
            .env(SCENARIO,&root));
    assert!(output.contains("judge assertions: score=0.875 child_launches="),"{output}");
    assert!(output.contains("live_pid=") && output.contains(" serve"),"{output}");
    assert!(output.contains("judge assertions: released; OS process ") && output.contains(" exited"),"{output}");
    assert!(output.contains("test result: ok. 1 passed"),"the scenario must execute its assertions:\n{output}");
}
