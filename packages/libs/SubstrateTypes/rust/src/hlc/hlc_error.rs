/// Errors from HLC wire decoding and from advancing a clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HLCError {
    /// Input length was not 16 bytes; carries the actual length.
    InvalidWireLength(usize),
    /// The clock to advance from is `(i64::MAX, i32::MAX)`, which has no
    /// representable successor. No stamp is emitted and a generator's
    /// state is unchanged.
    CounterExhausted,
}
