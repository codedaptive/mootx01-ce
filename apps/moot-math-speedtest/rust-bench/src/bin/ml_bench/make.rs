use super::measurement::Measurement;

pub(crate) fn make(algorithm: &'static str, params: String, t: (u64, u128, u128, u128)) -> Measurement {
    Measurement {
        algorithm,
        params,
        iterations: t.0,
        ns_per_call_min: t.1,
        ns_per_call_mean: t.2,
        ns_per_call_stddev: t.3,
    }
}
