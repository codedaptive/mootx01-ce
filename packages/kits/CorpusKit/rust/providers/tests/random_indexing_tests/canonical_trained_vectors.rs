// codechi:test rit
//! Context vectors and document embeddings after training on the canonical corpus are bit-identical.

use corpus_kit_providers::{RandomIndexingProvider, RI_WINDOW};
use synapsekit::EmbeddingProvider;

use super::support::*;

// MARK: - Context vector conformance

/// After training on the canonical mini-corpus, verify that the Rust port
/// produces bit-identical raw context vectors to the Swift port.
///
/// Comparison is at the IEEE-754 bit level (UInt32 / u32 bit patterns)
/// to catch any floating-point accumulation differences. Both ports use
/// the same scalar accumulation loop so divergence would indicate a logic
/// error, not a platform transcendental difference.
#[test]
fn canonical_context_vectors_match_swift() {
    let f = load_fixture();

    let mut provider = RandomIndexingProvider::new();
    for doc in &f.corpus {
        let terms: Vec<&str> = doc.iter().map(String::as_str).collect();
        provider.train(&terms, RI_WINDOW);
    }

    for entry in &f.context_vectors {
        let cv = provider
            .context_vector_for_term(&entry.term)
            .unwrap_or_else(|| panic!("'{}' must be in vocab after training on canonical corpus", entry.term));

        assert_eq!(
            cv.len(),
            entry.float_bits.len(),
            "context vector length mismatch for term '{}'",
            entry.term
        );

        let rust_bits: Vec<u32> = cv.iter().map(|&x| x.to_bits()).collect();
        assert_eq!(
            rust_bits, entry.float_bits,
            "context vector float bits mismatch for term '{}'\n\
             Rust (first 16): {:?}\n\
             Swift (first 16): {:?}",
            entry.term,
            &rust_bits[..rust_bits.len().min(16)],
            &entry.float_bits[..entry.float_bits.len().min(16)]
        );
    }
}

// MARK: - Document embedding conformance

/// After training on the canonical mini-corpus, verify that the Rust port
/// produces bit-identical document embeddings (Engram blocks + float vector
/// bit patterns) for the canonical probe texts.
///
/// This is the primary cross-port gate: any divergence in FNV seeding,
/// SplitMix64 draws, context accumulation, L2 normalisation, or
/// FloatSimHash projection will be caught here.
#[test]
fn canonical_document_embeddings_match_swift() {
    let f = load_fixture();

    let mut provider = RandomIndexingProvider::new();
    for doc in &f.corpus {
        let terms: Vec<&str> = doc.iter().map(String::as_str).collect();
        provider.train(&terms, RI_WINDOW);
    }
    provider.finalize();

    for entry in &f.document_embeddings {
        // --- Binary Engram lane ---
        let engram = provider
            .embed(&entry.text)
            .unwrap_or_else(|e| panic!("embed failed for '{}': {e:?}", entry.text));

        assert_eq!(
            engram.block0, entry.block0,
            "Engram block0 mismatch for text '{}': Rust={} Swift={}",
            entry.text, engram.block0, entry.block0
        );
        assert_eq!(
            engram.block1, entry.block1,
            "Engram block1 mismatch for text '{}': Rust={} Swift={}",
            entry.text, engram.block1, entry.block1
        );
        assert_eq!(
            engram.block2, entry.block2,
            "Engram block2 mismatch for text '{}': Rust={} Swift={}",
            entry.text, engram.block2, entry.block2
        );
        assert_eq!(
            engram.block3, entry.block3,
            "Engram block3 mismatch for text '{}': Rust={} Swift={}",
            entry.text, engram.block3, entry.block3
        );

        // --- Float lane ---
        let floats = provider
            .embed_float(&entry.text)
            .unwrap_or_else(|e| panic!("embed_float failed for '{}': {e:?}", entry.text));

        assert_eq!(
            floats.len(),
            entry.float_bits.len(),
            "float vector length mismatch for text '{}'",
            entry.text
        );

        let rust_bits: Vec<u32> = floats.iter().map(|&x| x.to_bits()).collect();
        assert_eq!(
            rust_bits, entry.float_bits,
            "float vector bit mismatch for text '{}'\n\
             Rust (first 8): {:?}\n\
             Swift (first 8): {:?}",
            entry.text,
            &rust_bits[..rust_bits.len().min(8)],
            &entry.float_bits[..entry.float_bits.len().min(8)]
        );
    }
}
