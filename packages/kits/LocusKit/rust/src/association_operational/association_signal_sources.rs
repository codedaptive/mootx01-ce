/// The set of signals that have contributed to an association, per
/// cookbook §2.4 bits 0–11 (a bitset). Each `const` is one independent bit
/// and `contains` tests membership. Modelled as a bitset rather than an
/// enum because more than one signal can be set at once. `Estate::associate`
/// (cookbook §10.8) sets none, so an association it writes has an empty set.
/// Bits 10–11 are reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssociationSignalSources(pub i64);
