// codechi:test rit
//! Tests of `RandomIndexingProvider`.
use super::super::*;
use engram_lib::Engram;
use synapsekit::EmbeddingProvider;

#[test]
fn training_accumulates_neighbour_index_vectors() {
    let mut provider = RandomIndexingProvider::new();
    provider.train(&["car", "engine", "drive"], RI_WINDOW);

    let cv = provider.context_vector_for_term("car");
    assert!(cv.is_some(), "car must have a context vector after training");

    // Verify accumulation: car's context = engine_index + drive_index
    let engine_idx = ri_index_vector("engine");
    let drive_idx = ri_index_vector("drive");
    let mut expected = vec![0.0f32; RI_DIMENSION];
    for d in 0..RI_DIMENSION {
        expected[d] = engine_idx[d] + drive_idx[d];
    }
    let got = cv.unwrap();
    assert_eq!(*got, expected, "context vector must equal sum of neighbour index vectors");
}

#[test]
fn training_counts_documents_and_document_frequency() {
    let mut provider = RandomIndexingProvider::new();
    provider.train(&["car", "car", "engine"], RI_WINDOW);
    provider.train(&["engine", "drive"], RI_WINDOW);
    provider.train(&[], RI_WINDOW);
    assert_eq!(provider.document_count(), 2, "an empty call is not a document");
    provider.finalize();
    // engine: df 2 of N 2 → ln(3/3) = 0; car: df 1 → ln(3/2).
    assert_eq!(provider.inverse_document_frequency_for_term("engine"), Some(0.0));
    assert_eq!(
        provider.inverse_document_frequency_for_term("car"),
        Some((3.0f32 / 2.0).ln())
    );
}

#[test]
fn self_position_is_excluded_from_context() {
    let mut provider = RandomIndexingProvider::new();
    // Single term, no neighbours — must have no context entry.
    provider.train(&["solo"], RI_WINDOW);
    assert!(
        provider.context_vector_for_term("solo").is_none(),
        "a term with no neighbours must have no context vector"
    );
}

#[test]
fn window_boundary_is_respected() {
    let mut provider = RandomIndexingProvider::new();
    let terms = ["car", "near", "also", "far", "x", "x", "x", "x", "x", "x", "x", "x"];
    provider.train(&terms, 2);

    let cv = provider.context_vector_for_term("car").expect("car must be in vocab");
    let near_idx = ri_index_vector("near");
    let also_idx = ri_index_vector("also");
    let mut expected = vec![0.0f32; RI_DIMENSION];
    for d in 0..RI_DIMENSION {
        expected[d] = near_idx[d] + also_idx[d];
    }
    assert_eq!(*cv, expected, "only terms within ±window contribute to context");
}

#[test]
fn embed_empty_returns_zero_engram() {
    let provider = RandomIndexingProvider::new();
    assert_eq!(provider.embed("").unwrap(), Engram::ZERO);
}

#[test]
fn embed_float_empty_returns_empty_vec() {
    let provider = RandomIndexingProvider::new();
    assert!(provider.embed_float("").unwrap().is_empty());
}

#[test]
fn oov_text_returns_zero_engram() {
    let provider = RandomIndexingProvider::new();
    assert_eq!(provider.embed("unknown word here").unwrap(), Engram::ZERO);
}

#[test]
fn oov_text_returns_empty_float_vec() {
    let provider = RandomIndexingProvider::new();
    assert!(provider.embed_float("unknown word").unwrap().is_empty());
}

#[test]
fn unfinalized_provider_returns_empty_float_vec() {
    let mut provider = RandomIndexingProvider::new();
    provider.train(&["car", "engine", "drive"], RI_WINDOW);
    assert!(
        provider.embed_float("car engine").unwrap().is_empty(),
        "embed_float must return empty before finalize()"
    );
}

#[test]
fn trained_text_returns_unit_length_float_vector() {
    let mut provider = RandomIndexingProvider::new();
    provider.train(&["car", "engine", "drive"], RI_WINDOW);
    provider.train(&["dog", "bark", "run"], RI_WINDOW);
    provider.finalize();
    let v = provider.embed_float("car engine").unwrap();
    assert!(!v.is_empty(), "embedFloat must be non-empty after training");
    let norm: f32 = v.iter().map(|&x| x * x).sum::<f32>().sqrt();
    assert!(
        (norm - 1.0).abs() < 1e-5,
        "embedFloat must return a unit vector; got norm={norm}"
    );
}

#[test]
fn embed_is_deterministic() {
    let corpus = vec![
        vec!["car", "engine", "drive", "road", "vehicle"],
        vec!["vehicle", "road", "transport", "car", "fuel"],
    ];
    let mut provider = RandomIndexingProvider::new();
    for doc in &corpus {
        provider.train(doc, RI_WINDOW);
    }
    provider.finalize();
    let e1 = provider.embed("car engine").unwrap();
    let e2 = provider.embed("car engine").unwrap();
    assert_eq!(e1, e2, "same text must produce same embedding");
}
