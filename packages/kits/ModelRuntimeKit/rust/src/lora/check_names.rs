use std::collections::BTreeSet;
use super::LoraRefusal;

pub(crate) fn check_names(adapter: &str, expected: &BTreeSet<&str>, found: &BTreeSet<&str>) -> Result<(), LoraRefusal> {
    if expected == found { return Ok(()); }
    Err(LoraRefusal::TensorNamesMismatch {
        adapter: adapter.into(),
        missing: expected.difference(found).map(|name| name.to_string()).collect(),
        unexpected: found.difference(expected).map(|name| name.to_string()).collect(),
    })
}
