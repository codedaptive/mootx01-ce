// codechi:test rit
//! Routing vectors for the mootai child seam and the in-process Tiny refusal.
//! Each vector uses its own stub child. The product judge test, which installs
//! a process-wide child in a fresh subprocess with a private executable, is in
//! tests/integration/mootai_route_child_tests.rs.

#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::sync::{Arc,OnceLock};
use fact_extraction_kit_providers::OnnxTinyPackage;
use model_runtime_kit::{ModelPackageDescriptor,RuntimeFailure};
use super::native_package_fixtures::{write_tiny_package,PEAK};
use super::{product_backend,route_load};
#[cfg(all(feature="arctic-selector",unix))]
use super::native_package_fixtures::judge_package;
#[cfg(all(feature="arctic-selector",unix))]
use super::JUDGE_BACKENDS;
#[cfg(all(feature="arctic-selector",unix))]
use fact_extraction_kit_providers::FactJudgePackage;
#[cfg(all(feature="arctic-selector",unix))]
use sha2::{Digest,Sha256};
#[cfg(unix)]
use model_runtime_kit::mootai_child::{MootAIChild,MootAIChildLimits};
#[cfg(unix)]
use std::ffi::OsString;
#[cfg(unix)]
use std::time::Instant;
use crate::test_scratch::ScratchDir;

/// A child script for a request it never answers: each launch appends one
/// byte to `$0/launches` and the child exits, so a launch leaves a trace
/// even when the child dies at once.
#[cfg(unix)]
const RECORD_LAUNCH:&str=r#"printf x >> "$0/launches"; exit 0"#;

#[cfg(unix)]
fn stub_child(script:&str,root:&Path)->MootAIChild {
    static EPOCH:OnceLock<Instant>=OnceLock::new();
    let prefix:Vec<OsString>=vec!["-c".into(),script.into(),root.as_os_str().to_owned()];
    let uptime=Arc::new(||EPOCH.get_or_init(Instant::now).elapsed().as_secs_f64());
    MootAIChild::with_clock("/bin/sh",prefix,MootAIChildLimits::new(0,0),uptime,None).unwrap()
}

fn tiny_fixture_descriptor(fixture:&ScratchDir)->ModelPackageDescriptor {
    write_tiny_package(fixture.path(),PEAK);
    OnnxTinyPackage::descriptor(fixture.path(),"v").unwrap()
}

/// A descriptor with no assets, for the routes that read only its
/// architecture and backend ABI: a hosted architecture, or a judge.
#[cfg(unix)]
fn bare_descriptor(package_id:&str,architecture:&str,backend_abi:&str)->ModelPackageDescriptor {
    ModelPackageDescriptor {
        package_id:package_id.into(),checkpoint_revision:"v".into(),assets:Vec::new(),
        tokenizer_hash:String::new(),architecture:architecture.into(),precision:"none".into(),
        backend_abi:backend_abi.into(),adapter_version:"v".into(),
        supported_task_kinds:["structured-generation".into()].into(),languages:["en".into()].into(),
        input_limit:1,output_limit:1,installed_bytes:0,estimated_peak_bytes:1,
    }
}

/// V1. A Tiny with a child routes to the child, and the route returns a
/// backend. The Tiny's child route loads lazily, so the stub is not
/// launched by this call.
#[cfg(unix)]
#[test]
fn v1_a_tiny_with_a_child_routes_to_the_child() {
    let fixture=ScratchDir::new("aria-route-v1");
    let descriptor=tiny_fixture_descriptor(&fixture);
    let child=stub_child("exit 0",fixture.path());
    match route_load(&descriptor,Some(&child)) {
        Ok(_) => {}
        Err(failure) => panic!("a Tiny with a child routes to the child; got Err({failure:?})"),
    }
}

/// V2. A Tiny with no child is `UnavailableBackend`. A Tiny is hosted by
/// mootai, so a process without a child has no backend for it and does not
/// load it in process.
#[test]
fn v2_a_tiny_without_a_child_is_unavailable_backend() {
    let fixture=ScratchDir::new("aria-route-v2");
    let descriptor=tiny_fixture_descriptor(&fixture);
    match route_load(&descriptor,None) {
        Err(RuntimeFailure::UnavailableBackend) => {}
        Err(failure) => panic!("a Tiny with no child is UnavailableBackend; got Err({failure:?})"),
        Ok(_) => panic!("a Tiny with no child is UnavailableBackend; it loaded in this process"),
    }
}

/// V3. A hosted architecture with a child is hosted by the child. The route
/// starts the child with the load and does not load the package in this
/// process. The stub never answers, so the load itself fails.
#[cfg(unix)]
#[test]
fn v3_a_hosted_architecture_loads_in_the_child() {
    let fixture=ScratchDir::new("aria-route-v3");
    std::fs::create_dir_all(fixture.path()).unwrap();
    let descriptor=bare_descriptor("gliclass-hosted-v3","gliclass-onnx","gliclass-v1");
    let child=stub_child(RECORD_LAUNCH,fixture.path());
    assert!(route_load(&descriptor,Some(&child)).is_err(),"the stub child never answers, so the load fails");
    assert!(child.child_launches()>=1,"a hosted architecture starts the child; launches = {}",child.child_launches());
}

/// V4. An unregistered judge is refused without asking the child. The child
/// is sent a judge only with the template digest of a registered package,
/// so an unregistered one never starts a child.
#[cfg(unix)]
#[test]
fn v4_an_unregistered_judge_is_refused_without_a_child_launch() {
    let fixture=ScratchDir::new("aria-route-v4");
    std::fs::create_dir_all(fixture.path()).unwrap();
    let descriptor=bare_descriptor("unregistered-judge-v4","stub-judge-v1",
        fact_extraction_kit_providers::fact_judge_runtime::BACKEND_ABI);
    let child=stub_child(RECORD_LAUNCH,fixture.path());
    assert!(matches!(route_load(&descriptor,Some(&child)),Err(RuntimeFailure::UnsupportedPackage)),
        "an unregistered judge is UnsupportedPackage");
    assert_eq!(child.child_launches(),0,"the child is not started for a judge with no registered digest");
}

/// V5. A registered judge with a child sends its template digest to the
/// child in the load frame. The stub reads that one frame and records its
/// body to `$0/stdin.bin`; the digest must appear in the recorded bytes.
#[cfg(all(feature="arctic-selector",unix))]
#[test]
fn v5_a_registered_judge_sends_its_template_digest_to_the_child() {
    // Reads one frame (its 4-byte big-endian length, then its body) and appends the body to `$0/stdin.bin`.
    const RECORD:&str=r#"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); [ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) 2>/dev/null >> "$0/stdin.bin"; }; "#;
    let fixture=ScratchDir::new("aria-route-v5");
    std::fs::create_dir_all(fixture.path()).unwrap();
    let root=fixture.canonical();
    let digest=format!("{:x}",Sha256::digest(b"judge-template-v5"));
    let directory=judge_package(&root,"judge",&digest,0.5);
    let package=FactJudgePackage::load(&directory,&digest).unwrap();
    let descriptor=fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package).unwrap();
    JUDGE_BACKENDS.register(package,&descriptor.package_id);
    let child=stub_child(&format!("{RECORD}next; exit 0"),&root);
    let _=route_load(&descriptor,Some(&child));
    let recorded=std::fs::read(root.join("stdin.bin")).unwrap_or_default();
    assert!(recorded.windows(digest.len()).any(|window|window==digest.as_bytes()),
        "the child's load frame must carry the judge's template digest; {} bytes were recorded",recorded.len());
}

#[test]
fn v6_the_in_process_factory_refuses_the_tiny() {
    let fixture=ScratchDir::new("aria-route-v6");
    let descriptor=tiny_fixture_descriptor(&fixture);
    match product_backend(&descriptor) {
        Err(RuntimeFailure::UnsupportedPackage) => {}
        Err(failure) => panic!("product_backend refuses a Tiny as UnsupportedPackage; got Err({failure:?})"),
        Ok(_) => panic!("product_backend refuses a Tiny as UnsupportedPackage; it loaded one in this process"),
    }
}

#[cfg(all(feature="arctic-selector",unix))]
#[test]
fn v7_a_judge_whose_identity_fails_is_refused_in_process() {
    let fixture=ScratchDir::new("aria-route-v7");
    std::fs::create_dir_all(fixture.path()).unwrap();
    let root=fixture.canonical();
    let digest=format!("{:x}",Sha256::digest(b"judge-template-v7"));
    let directory=judge_package(&root,"judge",&digest,0.5);
    let package=FactJudgePackage::load(&directory,&digest).unwrap();
    let descriptor=fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package).unwrap();
    JUDGE_BACKENDS.register(package,&descriptor.package_id);
    let mut tampered=descriptor.clone();
    tampered.estimated_peak_bytes+=1;
    match product_backend(&tampered) {
        Err(RuntimeFailure::UnsupportedPackage) => {}
        Err(failure) => panic!("a judge with an invalid identity is UnsupportedPackage; got Err({failure:?})"),
        Ok(_) => panic!("a judge with an invalid identity is UnsupportedPackage; it loaded in this process"),
    }
}
