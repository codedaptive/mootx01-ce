use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::moment_summary::{MomentSummary, RowLite, TimeRange};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_moment_summary(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n_rows in &[100usize, 1_000, 10_000, 100_000] {
        let rows: Vec<RowLite> = (0..n_rows)
            .map(|i| RowLite {
                fingerprint: Fingerprint256 {
                    block0: rng.next(),
                    block1: rng.next(),
                    block2: rng.next(),
                    block3: rng.next(),
                },
                capture_hlc: HLC {
                    physical_time: 1_700_000_000_000 + i as i64,
                    logical_count: 0,
                    node_id: 1,
                },
            })
            .collect();
        let window = TimeRange {
            start: HLC {
                physical_time: 1_700_000_000_000,
                logical_count: 0,
                node_id: 1,
            },
            end: HLC {
                physical_time: 1_700_000_000_000 + n_rows as i64,
                logical_count: 0,
                node_id: 1,
            },
        };
        let t = time_loop(warmup, measure, || {
            black_box(MomentSummary::summarize(
                &rows,
                window,
                MomentSummary::captured_during,
            ));
        });
        out.push(make("moment_summary", format!("rows={}", n_rows), t));
    }
    out
}
