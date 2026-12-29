/// A finder member's model kind. Each finder variant is one kind, and each of
/// its seed members runs that kind's runtime. Swift: `FactFinderMember`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FactFinderMember {
    Gliclass,
    Arctic,
}

impl FactFinderMember {
    /// The config spelling of `name` (`gliclass`, `arctic`), or `None`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "gliclass" => Some(Self::Gliclass),
            "arctic" => Some(Self::Arctic),
            _ => None,
        }
    }
}
