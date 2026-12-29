/// The declared trust raws (bits 18-23): verbatim (0) to ambient (6), the
/// `Trust` variants and the gate's legal values for the trust slot. A raw above
/// 6 is declared nowhere: the default recall filters and the typed reader both
/// read it as least trusted (ambient), and no write path admits one
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Refusals).
pub const TRUST_VALUES: std::ops::RangeInclusive<i64> = 0..=6;
