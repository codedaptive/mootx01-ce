// fact_vectors/fact_vector_pass.rs — one background import-tail fact pass.
/// One background import-tail fact pass (`EstateCoordinator::fact_vector_passes`,
/// begun by `begin_fact_vector_pass`).
#[derive(Debug)]
pub struct FactVectorPass {
    /// Names this run; a finishing run touches its entry only while the
    /// entry still carries this serial.
    pub serial: u64,
    /// The derived-rebuild span the pass opened, closed when it finishes.
    pub span: crate::coordinator::DerivedRebuildSpanToken,
    /// The pass's thread once the caller has spawned it
    /// (`attach_fact_vector_pass_thread`); joining it waits for the run,
    /// reruns included, to finish.
    pub thread: Option<std::thread::JoinHandle<()>>,
    /// Another import tail asked for a pass while this one ran: walk the
    /// debt once more before finishing.
    pub rerun: bool,
}
