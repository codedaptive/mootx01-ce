use super::{Flight, Flights, HostState, ModelHost};

/// The leader of one load in flight. `finish` settles the flight. Dropped
/// unsettled, the loader panicked: the model is recorded off and its joiners fail
/// with `Failed("<model>: load panicked")` (unless the load is a discarded backend
/// load, which records nothing and fails its joiners `Unloaded`), and the panic
/// goes on unwinding.
pub(super) struct Leader<'a, T: Clone> {
    pub(super) host: &'a ModelHost,
    pub(super) model: &'a str,
    pub(super) flights: fn(&mut HostState) -> &mut Flights<T>,
    pub(super) flight: Flight<T>,
    // The backend epoch captured as the flight was listed.
    pub(super) epoch: u64,
    // Whether the backend discard marks apply to this load.
    pub(super) discardable: bool,
    pub(super) armed: bool,
}
