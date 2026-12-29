//! LocusKit's contribution to the substrate write-gate vocabulary. Operational and
//! provenance slots with their cookbook §2.4 / §2.5 legal values; the substrate basis is
//! supplied by the gate. Frozen at open via `audit_gate::freeze`.

mod ever_accepted_slot;
mod frozen;
mod frozen_tunnel;
#[cfg(test)]
mod tests;
mod tunnel_retirement_slot;
mod tunnel_slots;
mod union_slots;

pub use self::ever_accepted_slot::ever_accepted_slot;
pub use self::frozen::frozen;
pub use self::union_slots::union_slots;
pub(crate) use self::frozen_tunnel::frozen_tunnel;
pub(crate) use self::tunnel_retirement_slot::tunnel_retirement_slot;
pub(crate) use self::tunnel_slots::tunnel_slots;
