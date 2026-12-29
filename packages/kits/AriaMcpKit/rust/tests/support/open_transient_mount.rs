use aria_mcp::estate_registry::{EstateOpening, EstateRegistry, OpenEstate};
use aria_mcp::server::RuntimeEstate;

/// Opens one transient in-memory estate in the registry's shared coordinator,
/// the way a mount is opened. Each call makes a new estate with a new UUID.
pub fn open_transient_mount(registry: &EstateRegistry) -> OpenEstate {
    registry
        .open_mount(RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT })
        .expect("a transient in-memory mount must open into the shared coordinator")
}
