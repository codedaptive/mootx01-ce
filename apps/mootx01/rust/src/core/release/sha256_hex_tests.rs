// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;

#[test]
fn sha256_of_known_bytes() {
    let dir = ScratchDir::new("mootx01-sha");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("x");
    std::fs::write(&p, b"abc").unwrap();
    assert_eq!(
        sha256_hex(&p).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
