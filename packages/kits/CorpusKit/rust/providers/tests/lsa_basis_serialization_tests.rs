// codechi:test zit
//! Cross-port basis-serialization conformance gate for `LsaProvider`.
//! Asserts byte-identical serialize, embed reproduction, AND
//! training-document-embedding reproduction, which exercises the U factor.
//! The U factor is retained so the blob matches Swift's full-SVDResult layout.

use corpus_kit_providers::LsaProvider;
use serde::Deserialize;

use crate::basis_fixture;
use basis_fixture::{decode_base64, BasisEmbeddingEntry};

const FIXTURE: &[u8] = include_bytes!("../../../Tests/SharedVectors/lsa_basis_blob.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LsaBasisFixture {
    blob_base64: String,
    corpus: Vec<String>,
    embeddings: Vec<BasisEmbeddingEntry>,
    doc0_float_bits: Vec<u32>,
}

fn load() -> LsaBasisFixture {
    serde_json::from_slice(FIXTURE).expect("lsa_basis_blob.json must be valid JSON")
}

fn trained_from_fixture(f: &LsaBasisFixture) -> LsaProvider {
    use corpus_kit_providers::LSA_PROJECTION_SEED;
    // rank=3, sweeps=30.
    // The shared fixture pins the 1.0 provider envelope (modelVersion "1.0.0").
    let mut p = LsaProvider::with_parameters("lsa-v1", "1.0.0", 3, 30, LSA_PROJECTION_SEED);
    for doc in &f.corpus {
        p.train(doc);
    }
    p.finalize();
    p
}

#[test]
fn rust_serialize_matches_swift_blob_byte_for_byte() {
    let f = load();
    let expected = decode_base64(&f.blob_base64);
    let actual = trained_from_fixture(&f).serialize_basis();
    assert_eq!(actual.len(), expected.len(), "LSA blob length mismatch");
    assert_eq!(
        actual, expected,
        "LSA serialize_basis() must be byte-identical to the Swift-emitted blob"
    );
}

/// SPEC C-6 and I-7; twin: LsaProviderTests.canonicalLsaConformanceEngram.
#[test]
fn canonical_lsa_conformance_engram() {
    use synapsekit::EmbeddingProvider;

    let fixture = load();
    let restored = LsaProvider::from_serialized_basis(&decode_base64(&fixture.blob_base64)).unwrap();
    assert!(!fixture.embeddings.is_empty());
    for entry in &fixture.embeddings {
        let actual = restored.embed(&entry.text).unwrap();
        assert_eq!(
            [actual.block0, actual.block1, actual.block2, actual.block3],
            [entry.block0, entry.block1, entry.block2, entry.block3],
            "engram blocks for '{}'", entry.text
        );
    }
}

#[test]
fn rust_deserialize_reproduces_fixture_embeddings() {
    let f = load();
    let blob = decode_base64(&f.blob_base64);
    let restored = LsaProvider::from_serialized_basis(&blob).expect("blob must deserialize");

    for entry in &f.embeddings {
        // The loop always computes float bits via embed_float(...).unwrap_or_default()
        // and compares them to the fixture; empty text yields an empty vector, so
        // float_bits are [] — matched by the fixture entry.
        let floats = restored.embed_float(&entry.text).unwrap_or_default();
        let bits: Vec<u32> = floats.iter().map(|x| x.to_bits()).collect();
        assert_eq!(bits, entry.float_bits, "float bits for '{}'", entry.text);
    }

    // Training-document embedding for doc 0 (exercises U retention).
    let doc0 = restored.document_embedding(0).unwrap_or_default();
    let doc0_bits: Vec<u32> = doc0.iter().map(|x| x.to_bits()).collect();
    assert_eq!(
        doc0_bits, f.doc0_float_bits,
        "doc-0 embedding must match Swift after deserialize"
    );
}
