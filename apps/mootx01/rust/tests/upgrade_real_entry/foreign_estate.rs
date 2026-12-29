// codechi:test rit
//! A foreign populated estate fails closed before the matrix step.

use std::path::PathBuf;
use std::sync::Arc;

use persistence_kit::storage::Storage;
use sha2::{Digest, Sha256};

use super::support::{create_plaintext_estate, describe, run, sqlite, Scratch, ESTATE};

#[test]
fn foreign_populated_estate_fails_closed_before_the_matrix_step() {
    let s = Scratch::new();
    create_plaintext_estate(&s);
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/kits/VaultKit/Tests/VaultKitTests/Fixtures/mempalace/knowledge_graph.sqlite3");
    let bytes = std::fs::read(&source).expect("read foreign fixture");
    assert_eq!(format!("{:x}", Sha256::digest(&bytes)), "81d2e4593cf5685571d38c33ead9277bc3771ec088f49efa1b1904d5147981ba");
    std::fs::copy(&source, s.database()).expect("copy foreign fixture into scratch estate");
    assert_eq!(std::fs::read(s.database()).unwrap(), bytes);

    let out = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let output = format!("{stdout}\n{stderr}");
    assert!(!out.status.success(), "foreign estate must be refused:\n{}", describe(&out));
    assert!(output.contains("audit chronology repair refused"), "{}", describe(&out));
    assert!(output.contains("missing audit table"), "{}", describe(&out));
    assert!(!output.contains("matrix records prepared"), "matrix must not run:\n{}", describe(&out));
    let storage: Arc<dyn Storage> = Arc::new(sqlite(&s));
    let format = genius_locus_kit::estate_format::EstateFormatStore::new(storage);
    assert_eq!(format.read_if_present().expect("read format without schema creation"), None);
}
