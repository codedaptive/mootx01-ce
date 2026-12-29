thread_local! {
    /// The daemon is already held down by an enclosing `hold`; every step
    /// inside it runs its work without stopping or starting anything.
    pub(super) static HELD_BY_ENCLOSING_HOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
