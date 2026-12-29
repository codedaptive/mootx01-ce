use std::collections::BTreeMap;

/// One kind's accept rule at one level: accept when the strong variant's
/// byte `A >= t_a`, or when `A >= b_a` and some weak variant's byte
/// `B >= t_b[variant]`. An empty `t_b` is "A alone": accept at `A >= t_a`
/// only, with `b_a == t_a` (no backup band), so each A-alone rule has one
/// form and two maps that route alike compare equal. Bytes are score bytes
/// (`signal_byte`). Swift: `FactLevelRule`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactLevelRule {
    /// The variant whose score is `A`; it is the kind's trusted variant while
    /// the rule applies (its best span is read, its probability the entry's
    /// confidence).
    pub strong: String,
    /// The strong variant's accept byte (`tA`).
    pub t_a: u8,
    /// The backup band floor (`bA`): an `A` in `b_a..t_a` needs a weak variant.
    pub b_a: u8,
    /// Weak variant → its accept byte (`tB`), never `strong`; empty for "A
    /// alone" (then `b_a == t_a`).
    pub t_b: BTreeMap<String, u8>,
}
