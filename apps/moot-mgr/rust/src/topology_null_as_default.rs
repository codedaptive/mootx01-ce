// topology_null_as_default.rs — topology_null_as_default: the serde reader the `/api/graph` v4
// level decode types use so a JSON null reads as an absent key, as Swift's `decodeIfPresent`
// does. `#[serde(default)]` alone covers only an absent key.

use serde::{Deserialize, Deserializer};

/// The value at this key, or `T::default()` when it is null. Pair it with `#[serde(default)]`
/// so an absent key also reads as the default.
pub fn topology_null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
