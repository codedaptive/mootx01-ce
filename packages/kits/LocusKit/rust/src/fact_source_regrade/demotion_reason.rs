use super::*;

/// The reason a demotion event records. With the source's prior access known
/// it names the change; without it (a drawer that lands after its facts, a held
/// row whose stored bitmap cannot be read, an arrival, the upgrade backfill) it
/// names the source holding stricter access. Access fields print as lowercase
/// hex of bits 6-23 in place.
pub fn demotion_reason(source_id: &str, prior: Option<i64>, after: i64) -> String {
    match prior {
        None => format!("contested: source {source_id} holds stricter access than this accepted fact"),
        Some(prior) => format!("contested: source {source_id} tightened its access from {:x} to {:x}",
            prior & ACCESS_MASK, after & ACCESS_MASK),
    }
}
