//! The per-tuple argument grammars. Twin of Swift
//! `FirstPartyProviderCatalog.validateArguments`: the same checks in the same
//! order, with the same messages, paths, allowed values, corrections and data
//! codes.

mod admitted_contract_version;
mod exclusive_groups;
mod older_grammar;
mod validate_arguments;
mod value;

#[cfg(test)]
mod admitted_contract_version_tests;
#[cfg(test)]
mod exclusive_groups_tests;
#[cfg(test)]
mod older_grammar_tests;
#[cfg(test)]
mod validate_arguments_tests;
#[cfg(test)]
mod value_tests;
#[cfg(test)]
mod strings_tests;

use serde_json::Value;

pub use admitted_contract_version::admitted_contract_version;
pub use validate_arguments::validate_arguments;

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}
