//! The cost of the span-encode duty's debt reads on SQLite. The integration
//! group's `debt_index_tests` pins which partial index each read uses.
//!
//! The bench (skipped unless MOOT_DEBT_BENCH_N is set) times each read at N
//! drawers and N facts with 0%, 8% and 100% of them owed:
//!
//!   MOOT_DEBT_BENCH_N=1000000 CARGO_TEST_ARGS="--release --test validation debt_index -- --nocapture" \
//!     make test-one DIR=packages/kits/LocusKit/rust GROUP=validation

use std::time::Instant;

use locus_kit::drawer_store::DrawerStore;

use crate::debt_index_fixture::{column, estate};

#[test]
fn debt_read_cost() {
    let Some(count) = std::env::var("MOOT_DEBT_BENCH_N").ok().and_then(|v| v.parse::<usize>().ok()).filter(|n| *n > 0) else { return };
    for owed_per_mille in [0, 80, 1000] {
        let (db, store) = estate(count, owed_per_mille);
        let mid_drawer = column(&db, &format!("SELECT id FROM drawers ORDER BY id LIMIT 1 OFFSET {}", count / 2), vec![], 0).remove(0);
        let mid_fact = column(&db, &format!("SELECT id FROM kg_facts ORDER BY id LIMIT 1 OFFSET {}", count / 2), vec![], 0).remove(0);
        let reads: Vec<(&str, Box<dyn Fn()>)> = vec![
            ("span page", Box::new(|| { store.span_index_debt_batch(64, None).unwrap(); })),
            ("span page after cursor", Box::new(|| { store.span_index_debt_batch(64, Some(&mid_drawer)).unwrap(); })),
            ("span count", Box::new(|| { store.count_span_index_debt().unwrap(); })),
            ("fact page", Box::new(|| { store.fact_vector_debt_batch(64, None).unwrap(); })),
            ("fact page after cursor", Box::new(|| { store.fact_vector_debt_batch(64, Some(&mid_fact)).unwrap(); })),
            ("fact count", Box::new(|| { store.count_fact_vector_debt().unwrap(); })),
            ("holder count", Box::new(|| { store.count_retired_fact_vector_holders().unwrap(); })),
        ];
        for (name, read) in reads {
            read();
            let start = Instant::now();
            for _ in 0..10 { read(); }
            println!("BENCH N={count} owed={}% {name}: {:.3} ms", owed_per_mille / 10, start.elapsed().as_secs_f64() * 100.0);
        }
    }
}
