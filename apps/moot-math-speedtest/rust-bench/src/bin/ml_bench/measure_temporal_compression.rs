use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::temporal_compression::{TemporalCompression, WindowLevel};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_temporal_compression(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n_rows in &[100usize, 1_000, 10_000] {
        let rows: Vec<Fingerprint256> = (0..n_rows)
            .map(|_| Fingerprint256 {
                block0: rng.next(),
                block1: rng.next(),
                block2: rng.next(),
                block3: rng.next(),
            })
            .collect();
        let start = HLC {
            physical_time: 1_700_000_000_000,
            logical_count: 0,
            node_id: 1,
        };
        let end = HLC {
            physical_time: 1_700_000_000_000 + 3600,
            logical_count: 0,
            node_id: 1,
        };
        let t = time_loop(warmup, measure, || {
            black_box(TemporalCompression::compress(
                &rows,
                start,
                end,
                WindowLevel::Hour,
            ));
        });
        out.push(make(
            "temporal_compression_compress",
            format!("rows={}", n_rows),
            t,
        ));
    }
    out
}
