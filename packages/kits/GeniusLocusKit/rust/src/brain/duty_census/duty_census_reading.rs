// brain/duty_census/duty_census_reading.rs — one answer of the duty census.

/// One answer of the duty census: the debt it reported and the instant it
/// reported it (the `now_millis` the duty queue passed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DutyCensusReading {
    pub count: usize,
    pub at_millis: i64,
}
