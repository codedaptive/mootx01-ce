//! Scoped recall's tunnel cap: the recipe stops adding tunnel far-ends to the scope at this count.

/// Ceiling on tunnel far-ends added to the scope: a DENIAL-OF-SERVICE GUARD,
/// not a ranking knob. A cue that names a person reaches their profile, and
/// every memory tunnelled to that profile (a whole history, over a thousand
/// memories in a benchmark life) must join the scope; a lower cap keeps only
/// a store-order prefix of it. 65,536 matches the recall pool's
/// `RECALL_POOL_CEILING`.
pub const SCOPED_TUNNEL_CAP: usize = 65_536;
