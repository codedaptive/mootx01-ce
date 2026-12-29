use std::collections::BTreeSet;

use super::v2_invalid_argument::V2InvalidArgument;

/// The error for arguments that are not a JSON object, naming the keys the
/// operation declares. Decoders with their own key rules use it for the
/// non-object case so every operation words it the same way.
pub fn not_an_object<'a>(allowed: impl IntoIterator<Item = &'a str>) -> V2InvalidArgument {
    let allowed: BTreeSet<&str> = allowed.into_iter().collect();
    V2InvalidArgument::new("$", "arguments must be a JSON object")
        .allowed(allowed.iter().map(|key| (*key).to_owned()))
        .correction("Pass an object whose keys are declared by this tool.")
}
