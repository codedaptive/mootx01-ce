/// Validated door values for `moot_memory_search`. "guess" is a legal spelling at
/// decode; the service resolves it against the provisioned DoorManifest because that
/// requires the estate handle. "hedge" and "thorough" are reserved at the recipe
/// layer and unknown here; they are rejected at decode with -32602.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2SearchDoor { Guess, Raw, Rrf, MatrixAware, Discriminative }
