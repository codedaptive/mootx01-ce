// encode_speed.rs: `EncodeSpeed`, the encode speed of the ingest drain.

/// The encode SPEED a corpus's ingest drain runs its embedding work at — the
/// user/AI-declared knob. SPEED axis ONLY; the write strategy (bulk transaction
/// vs stream) is chosen automatically by source size, never by this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeSpeed {
    /// Push the cores: the embed fan-out uses all logical cores. Default — the
    /// user is waiting for content to become searchable.
    Foreground,
    /// Yield to the machine: the embed fan-out is capped to ~a quarter of cores,
    /// for very large imports where draining hard would saturate the host.
    Background,
}
