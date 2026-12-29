// candidate_window.rs: one crate-private arithmetic rule (the two window steps and the message for the overflow they refuse); the three items stay together under the small-files conversion.
//! Candidate windows use saturating and checked arithmetic so a caller-supplied limit cannot overflow.

pub(crate) const OVERFLOW_MESSAGE: &str = "candidate window exceeds the representable bound";

pub(crate) fn initial(limit: usize, floor: usize) -> usize {
    limit.saturating_mul(4).max(floor)
}

pub(crate) fn doubled(k: usize) -> Option<usize> {
    k.checked_mul(2)
}


#[cfg(test)]
mod tests;
