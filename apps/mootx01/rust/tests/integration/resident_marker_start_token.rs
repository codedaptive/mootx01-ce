// codechi:test rit
#![cfg(any(target_os = "macos", target_os = "linux"))]

extern crate sqlcipher;

use mootx01_cli::core::resident_marker::{process_start_token, ResidentMarker};
use mootx01_cli::test_support::ScratchDir;

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn start_token_names_one_process() {
    let own = std::process::id();
    let first = process_start_token(own).expect("own start token");
    assert_eq!(process_start_token(own), Some(first), "stable for one process");
    let mut child = std::process::Command::new("sleep").arg("30").spawn().expect("spawn sleep");
    let child_token = process_start_token(child.id());
    let _ = child.kill();
    let _ = child.wait();
    assert!(child_token.is_some() && child_token != Some(first), "a child has its own token");
    assert_eq!(process_start_token(2_147_000_000), None, "a pid nobody holds has no token");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_marker_names_a_live_resident_only_with_pid_image_and_token() {
    let own = std::process::id();
    let own_token = process_start_token(own);
    assert!(!ResidentMarker { pid: own, start_token: own_token, port: Some(4242) }.names_live_resident(),
        "our own pid is never a resident");
    assert!(!ResidentMarker { pid: 2_147_000_000, start_token: None, port: None }.names_live_resident(),
        "a pid nobody holds is stale");
    let mut child = std::process::Command::new("sleep").arg("30").spawn().expect("spawn sleep");
    let marker = ResidentMarker { pid: child.id(), start_token: process_start_token(child.id()), port: Some(1) };
    let live = marker.names_live_resident();
    let _ = child.kill();
    let _ = child.wait();
    assert!(!live);
    let image_dir = ScratchDir::new("resident-marker-image");
    std::fs::create_dir_all(&image_dir).unwrap();
    let lookalike = image_dir.join("mootx01-lookalike");
    std::fs::copy("/bin/sleep", &lookalike).expect("copy sleep as a mootx01 image");
    #[cfg(target_os = "macos")]
    {
        let signed = std::process::Command::new("codesign").args(["-s", "-", "--force"]).arg(&lookalike).output()
            .expect("run codesign");
        assert!(signed.status.success(), "ad-hoc sign the lookalike: {} {}", signed.status,
            String::from_utf8_lossy(&signed.stderr));
    }
    let mut resident = std::process::Command::new(&lookalike).arg("30").spawn().expect("spawn lookalike");
    let token = process_start_token(resident.id()).expect("token of the lookalike");
    let with_token = ResidentMarker { pid: resident.id(), start_token: Some(token), port: Some(1) }.names_live_resident();
    let pid_only = ResidentMarker { pid: resident.id(), start_token: None, port: None }.names_live_resident();
    let wrong_token = ResidentMarker { pid: resident.id(), start_token: Some(token.wrapping_add(1)), port: Some(1) }.names_live_resident();
    let _ = resident.kill();
    let _ = resident.wait();
    assert!(with_token, "a live mootx01 image with its own token is the resident");
    assert!(!pid_only, "a pid-only marker never proves its writer");
    assert!(!wrong_token, "a token from another instant is stale");
    let dir = ScratchDir::new("resident-marker");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("estate.pid");
    ResidentMarker::current(4321).write(&path).unwrap();
    assert_eq!(ResidentMarker::read(&path), Some(ResidentMarker { pid: own, start_token: own_token, port: Some(4321) }));
}
