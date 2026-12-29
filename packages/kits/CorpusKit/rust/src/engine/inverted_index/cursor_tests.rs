// codechi:test zit
//! The private cursor checked against a linear reference.

use super::*;
use super::posting_cursor::PostingCursor;
use crate::engine::sparse_types::{ImpactPosting, SparseHit};

/// Failure mode: the galloping seek lands on a different posting than a
/// linear scan, the block index drifts from `position / 128`, or the
/// partition-point block lookup picks a different block than the linear
/// walk, at a block boundary, between postings, or past the end.
#[test]
fn seek_and_block_max_match_the_linear_reference() {
    // 12 full blocks plus a partial one; ordinals are the even numbers from
    // 2, so 0 and 1 fall before the list and every odd number between postings.
    let count = BLOCK_SIZE * 12 + 37;
    let postings: Vec<OrdinalPosting> = (0..count)
        .map(|i| OrdinalPosting { ordinal: (i * 2 + 2) as ItemOrdinal, impact: 1 + ((i * 37) % 97) as i32 })
        .collect();
    let block_max: Vec<i32> =
        postings.chunks(BLOCK_SIZE).map(|b| b.iter().map(|p| p.impact).max().unwrap()).collect();
    let block_last_ordinal: Vec<ItemOrdinal> =
        postings.chunks(BLOCK_SIZE).map(|b| b.last().unwrap().ordinal).collect();
    let cursor = || PostingCursor::new(0, 97, 3, &postings, &block_max, &block_last_ordinal);
    let linear_seek = |start: usize, target: ItemOrdinal| {
        let mut p = start;
        while p < count && postings[p].ordinal < target { p += 1; }
        p
    };
    let linear_block_max = |target: ItemOrdinal| {
        block_last_ordinal
            .iter()
            .position(|&last| last >= target)
            .map_or(0, |i| i64::from(block_max[i]) * 3)
    };
    // Before the list, every posting, every gap, and past the end.
    let targets: Vec<ItemOrdinal> = (0..=(count * 2 + 4) as ItemOrdinal).collect();

    // One cursor seeking forward through every target, as the WAND loop does.
    let mut chained = cursor();
    for &target in &targets {
        assert_eq!(chained.block_max_contribution(target), linear_block_max(target), "chained bound {target}");
        let expected = linear_seek(chained.position, target);
        chained.seek(target);
        assert_eq!(chained.position, expected, "chained seek {target}");
        assert_eq!(chained.block_index, chained.position / BLOCK_SIZE);
    }
    // A fresh cursor per target: the longest gallop from the head.
    for &target in &targets {
        let mut fresh = cursor();
        assert_eq!(fresh.block_max_contribution(target), linear_block_max(target), "fresh bound {target}");
        fresh.seek(target);
        assert_eq!(fresh.position, linear_seek(0, target), "fresh seek {target}");
        assert_eq!(fresh.block_index, fresh.position / BLOCK_SIZE);
    }
    // advance keeps the block index across every boundary.
    let mut walker = cursor();
    while !walker.is_exhausted() {
        walker.advance();
        assert_eq!(walker.block_index, walker.position / BLOCK_SIZE);
    }
}

/// Failure mode: the build numbers items out of item_id order, so a
/// traversal, pivot or tie-break on ordinals disagrees with one on the ids.
#[test]
fn ordinals_follow_string_order() {
    // Mixed lengths, prefixes, digits and cases, drawn in shuffled order.
    let mut rng = ZipfLcg { state: 0x0D1A_15EE_D000_0002 };
    let chars: Vec<char> = "0123456789abcdefABCDEF-_".chars().collect();
    let mut ids: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    while ids.len() < 3_000 {
        let length = 1 + rng.next(12);
        let id: String = (0..length).map(|_| chars[rng.next(chars.len())]).collect();
        if seen.insert(id.clone()) { ids.push(id); }
    }
    // Spread the ids over several terms in draw order (unsorted postings).
    let mut postings: HashMap<u32, Vec<ImpactPosting>> = HashMap::new();
    for (n, id) in ids.iter().enumerate() {
        postings
            .entry((n % 7) as u32)
            .or_default()
            .push(ImpactPosting { item_id: id.clone(), impact: 1 + (n % 13) as i32 });
    }
    let index = InvertedIndex::new(postings, ids.len());
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(index.item_ids, sorted);
    assert!(index.item_ids.windows(2).all(|w| w[0] < w[1]));
    // Hits map back to the right ids: every item's exhaustive score equals
    // the impacts posted under its own id.
    let query: Vec<(u32, i32)> = (0..7).map(|t| (t, 1)).collect();
    let all = index.exhaustive_scan(&query, ids.len());
    assert_eq!(all.len(), ids.len());
    let expected: HashMap<&str, f32> =
        ids.iter().enumerate().map(|(n, id)| (id.as_str(), (1 + (n % 13) as i32) as f32 / QUANT_SCALE as f32)).collect();
    assert!(all.iter().all(|h| expected[h.item_id.as_str()] == h.impact));
}

/// 64-bit LCG (Knuth MMIX constants), drawing `(state >> 33) % bound`:
/// the Zipf generator of tests/inverted_index_tests/mod.rs.
struct ZipfLcg {
    state: u64,
}

impl ZipfLcg {
    fn next(&mut self, bound: usize) -> usize {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 33) % bound as u64) as usize
    }

    fn query_terms(&mut self, count: usize, term_count: usize) -> Vec<u32> {
        let mut terms: Vec<u32> = Vec::new();
        while terms.len() < count {
            let term = (if self.next(4) == 0 { self.next(100) } else { self.next(term_count) }) as u32;
            if !terms.contains(&term) { terms.push(term); }
        }
        terms
    }
}

/// Failure mode: a block lookup that walks the block list from block 0 (or
/// any lookup linear in the block count) makes the 40-term query's boundary
/// comparisons exceed lookups × (⌈log2(max_blocks)⌉ + 1), the most binary
/// searches can make; the looser steps × terms × (⌈log2(max_blocks)⌉ + 1)
/// bound is asserted too. Counts, not time, so the guard is deterministic.
#[test]
fn long_query_boundary_comparisons_are_logarithmic() {
    const DOCS: usize = 20_000;
    const TERMS: usize = 2_000;
    const SEED: u64 = 0x5EED_B10C_4A11_0001;
    // The Zipf corpus: term t in min(20,000, 30,000 / (t + 1)) documents.
    let mut rng = ZipfLcg { state: SEED };
    let mut postings: HashMap<u32, Vec<ImpactPosting>> = HashMap::new();
    for t in 0..TERMS {
        let df = DOCS.min(30_000 / (t + 1));
        let mut a = rng.next(DOCS) | 1;
        while a % 5 == 0 { a += 2; }
        let b = rng.next(DOCS);
        let list = (0..df)
            .map(|j| ImpactPosting { item_id: format!("d{:05}", (j * a + b) % DOCS), impact: 1 + rng.next(50) as i32 })
            .collect();
        postings.insert(t as u32, list);
    }
    let index = InvertedIndex::new(postings, DOCS);
    let terms = ZipfLcg { state: SEED ^ 0x40 }.query_terms(40, TERMS);
    let query: Vec<(u32, i32)> = terms.iter().map(|&t| (t, QUANT_SCALE)).collect();
    let (hits, work) = index.top_k_counting(&query, 10, Algorithm::BlockMaxWand);
    let (lookups, comparisons, steps) = (work.block_lookups, work.boundary_comparisons, work.posting_steps);
    let plain = index.top_k(&query, 10, Algorithm::BlockMaxWand);
    let key = |h: &[SparseHit]| h.iter().map(|x| (x.item_id.clone(), x.impact.to_bits())).collect::<Vec<_>>();
    assert_eq!(key(&hits), key(&plain), "counting changes nothing");
    let longest = terms.iter().map(|&t| DOCS.min(30_000 / (t as usize + 1))).max().unwrap();
    let max_blocks = longest.div_ceil(BLOCK_SIZE);
    let log2_ceil = max_blocks.next_power_of_two().trailing_zeros() as usize;
    let bound = steps * terms.len() * (log2_ceil + 1);
    // Per lookup: a binary search over at most max_blocks blocks probes at
    // most ⌈log2(max_blocks)⌉ + 1 of them; a walk from block 0 averages more.
    let per_lookup_bound = lookups * (log2_ceil + 1);
    eprintln!(
        "BM25-BMW cost guard: steps {steps}, lookups {lookups}, boundary comparisons {comparisons}, \
         bound {bound}, per-lookup bound {per_lookup_bound}, max_blocks {max_blocks}"
    );
    assert!(steps > 0 && comparisons > 0);
    assert!(comparisons <= bound, "comparisons {comparisons} > bound {bound}");
    assert!(comparisons <= per_lookup_bound, "comparisons {comparisons} > per-lookup bound {per_lookup_bound}");
}
