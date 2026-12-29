//! Integration tests for `DrawerStore::fingerprints_captured_in` and
//! `DrawerStore::fingerprint_bit_series`.
//!
//! Instants are epoch milliseconds, the same instants as the seconds-based
//! fixture in the other port. `bucket_seconds` stays in seconds to match
//! `bucketSeconds: Int` there, and the store converts it to ms.
//!
//! Shared fixture (epoch milliseconds relative to EPOCH_NOW = 1_700_100_000_000):
//!   d1.event_time = EPOCH_NOW            (content: "temporal-fixture-alpha")
//!   d2.event_time = EPOCH_NOW + 100_000  (content: "temporal-fixture-beta")
//!   d3.event_time = EPOCH_NOW + 200_000  (content: "temporal-fixture-gamma")
//!
//! Bucket boundary test — ending_at = EPOCH_NOW + 300_000 ms, bucket = 100 s, 3 buckets:
//!   bucket[0] = [EPOCH_NOW,          EPOCH_NOW+100_000)  → d1 only
//!   bucket[1] = [EPOCH_NOW+100_000,  EPOCH_NOW+200_000)  → d2 only (edge → later bucket)
//!   bucket[2] = [EPOCH_NOW+200_000,  EPOCH_NOW+300_000]  → d3 only (edge → later bucket)
//!
//! The tests live under `temporal_reads_tests/`; the shared fixture is in `support.rs`.

mod support;
mod fingerprints_captured_in;
mod fingerprint_bit_series;
mod gated_write_fingerprint;
