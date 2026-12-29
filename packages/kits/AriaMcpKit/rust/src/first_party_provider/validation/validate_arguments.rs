//! The argument check of one provider call against its tuple's grammar.

use serde_json::{Map, Value};

use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use crate::v2::codec::{echo, V2DecodeResult, V2InvalidArgument};
use crate::v2::operation::V2OperationDescriptor;

use super::super::contract_identity::REVIEW_INTRODUCED_VERSION;
use super::super::{catalog, CONTRACT_VERSION};
use super::{exclusive_groups, older_grammar, strings, value};

/// The operations only the current tuple may call.
const CURRENT_ONLY_OPERATIONS: [&str; 2] = ["moot_review_fact", "moot_connection_proposals"];

/// Check `arguments` for operation `name` against the grammar of
/// `contract_version`. The fixed catalog is the provider's admission
/// authority: no call reaches a lower v2 decoder with an undeclared key or a
/// value outside the advertised schema. A name outside the catalog is
/// METHOD_NOT_FOUND; every other refusal is INVALID_PARAMS with structured data.
pub fn validate_arguments(
    name: &str,
    arguments: &Map<String, Value>,
    contract_version: &str,
) -> Result<(), JSONRPCError> {
    let Some((descriptor, properties)) = catalog::descriptor(name)
        .and_then(|descriptor| Some((descriptor, descriptor.input_schema["properties"].as_object()?)))
    else {
        return Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}")));
    };
    check(descriptor, properties, arguments, contract_version).map_err(V2InvalidArgument::into_jsonrpc_error)
}

fn check(
    descriptor: &V2OperationDescriptor,
    properties: &Map<String, Value>,
    arguments: &Map<String, Value>,
    contract_version: &str,
) -> V2DecodeResult<()> {
    let name = descriptor.public_name.as_str();
    if contract_version != *CONTRACT_VERSION && CURRENT_ONLY_OPERATIONS.contains(&name) {
        return Err(V2InvalidArgument::new(
            "arguments",
            format!("{name} requires FirstPartyProvider {REVIEW_INTRODUCED_VERSION}"),
        )
        .correction(format!("Send contract_version {REVIEW_INTRODUCED_VERSION} to call {name}.")));
    }
    // Byte-exact membership, sorted by UTF-8 bytes.
    let mut undeclared: Vec<&str> =
        arguments.keys().map(String::as_str).filter(|key| !properties.contains_key(*key)).collect();
    undeclared.sort_unstable();
    if !undeclared.is_empty() {
        return Err(V2InvalidArgument::new(
            "arguments",
            format!("Undeclared argument(s) for {name}: {}.", echo(&undeclared.join(", "))),
        )
        .allowed(properties.keys().cloned())
        .correction("Remove the argument or use one of the declared keys."));
    }
    older_grammar::check_older_grammar(name, properties, arguments, contract_version)?;
    // Present means present: a null value satisfies `required` and counts in
    // an exclusive group, as in the Swift port.
    for key in strings(&descriptor.input_schema["required"]) {
        if !arguments.contains_key(key) {
            return Err(V2InvalidArgument::new(key, format!("Missing required argument '{key}'.")));
        }
    }
    exclusive_groups::check_exclusive_groups(&descriptor.input_schema, arguments)?;
    for (key, value) in arguments {
        if let Some(property) = properties.get(key).and_then(Value::as_object) {
            value::check_value(value, property, key)?;
        }
    }
    Ok(())
}
