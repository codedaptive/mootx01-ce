// codechi:test zit
//! The exactness cross-check against the naive reference.

use super::*;

// ── Exactness cross-check (reference gate) ────────────────────────────────

/// Exactness gate: MaxSimScorer must match the naive double-loop reference
/// on random 256-bit Engram inputs across several configurations.
///
/// Seed: 0xCAFE_BABE_DEAD_BEEF (the canonical substrate seed).
#[test]
fn exactness_gate_random_engrams() {
    let scorer = MaxSimScorer::new();

    // xorshift64 with canonical seed.
    let mut rng: u64 = 0xCAFE_BABE_DEAD_BEEF;
    let mut next_u64 = || -> u64 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let mut random_engram = || -> Engram {
        Engram::new(next_u64(), next_u64(), next_u64(), next_u64())
    };

    let configs: &[(usize, usize, usize, usize)] = &[
        (3, 2, 3, 2),
        (5, 3, 4, 3),
        (8, 1, 5, 4),
        (4, 4, 2, 10),
        (6, 2, 1, 3),
    ];

    for &(n_docs, n_query_toks, n_doc_toks, k) in configs {
        let mut documents: BTreeMap<String, Vec<Engram>> = BTreeMap::new();
        for i in 0..n_docs {
            let tokens: Vec<Engram> = (0..n_doc_toks).map(|_| random_engram()).collect();
            documents.insert(format!("item{}", i), tokens);
        }
        let query: Vec<Engram> = (0..n_query_toks).map(|_| random_engram()).collect();

        let scored    = scorer.score(&query, &documents, k);
        let reference = naive_max_sim(&query, &documents, k);

        assert_eq!(
            scored, reference,
            "mismatch on config (n_docs={}, n_query={}, n_doc_toks={}, k={})",
            n_docs, n_query_toks, n_doc_toks, k
        );
    }
}

/// Perfect match: single token, identical doc token → score = 256.
#[test]
fn perfect_match_score_256() {
    let scorer = MaxSimScorer::new();

    let token = Engram::new(0xDEAD_BEEF_CAFE_BABE, 0x1234_5678_9ABC_DEF0, 0, 0);
    let documents = docs(vec![
        ("exact", vec![token.clone()]),
        ("other", vec![Engram::new(0, 0, 0, 0)]),
    ]);

    let results = scorer.score(&[token], &documents, 2);
    assert_eq!(results[0].item_id, "exact");
    assert_eq!(results[0].score,   256);
}
