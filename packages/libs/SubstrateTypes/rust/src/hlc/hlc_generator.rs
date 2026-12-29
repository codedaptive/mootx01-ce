/// Per-replica HLC generator. SPEC I-28 requires one generator per
/// HLC-ordered sequence: two generators stamping the same sequence would
/// not see each other's state and could emit equal or out-of-order stamps.
///
/// Three operations follow the HLC paper (Kulkarni et al., 2014):
///
///   send(now):            "I'm emitting an event at wall time `now`."
///   receive(remote, now): "I'm consuming an event; advance local."
///   current_time():       read-only snapshot.
///
/// Thread-safety: this struct is not internally synchronized, and `send`
/// and `receive` take `&mut self`. A caller that shares one generator
/// across threads must serialize access itself (for example, behind a
/// `Mutex`) so the generator's emitted timestamps stay in a single
/// monotonic sequence.
#[derive(Debug, Clone)]
pub struct HLCGenerator {
    /// Replica identifier stamped on every emitted HLC.
    pub node_id: i32,
    pub(super) last_physical: i64,
    pub(super) last_logical: i32,
}
