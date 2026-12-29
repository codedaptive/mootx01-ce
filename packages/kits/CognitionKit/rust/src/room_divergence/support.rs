//! Test setup for room_divergence: the `keys` builder, also used by try_run_estate_divergence's tests.

pub(crate) fn keys(ks: &[&str]) -> Vec<String> {
    ks.iter().map(|k| k.to_string()).collect()
}
