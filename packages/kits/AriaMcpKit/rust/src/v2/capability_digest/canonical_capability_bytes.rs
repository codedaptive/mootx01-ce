use super::write_canonical_json::write_canonical_json;
use super::write_json_string::write_json_string;
use super::CapabilityOperationDefinition;

/// Return the canonical material for effective callable operations.
///
/// Definitions are sorted by public name and then by their complete canonical
/// representation, which makes the result independent of catalog insertion
/// order while remaining deterministic for malformed duplicate names. Build
/// identity and all other runtime-only fields are intentionally absent.
pub fn canonical_capability_bytes(
    definitions: &[CapabilityOperationDefinition],
) -> Vec<u8> {
    let mut operations: Vec<(String, Vec<u8>)> = definitions
        .iter()
        .map(|definition| {
            (
                definition.name.clone(),
                canonical_operation_bytes(definition),
            )
        })
        .collect();
    operations.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.cmp(&right.1))
    });

    let mut output = Vec::from(&b"{\"operations\":["[..]);
    for (index, (_, operation)) in operations.iter().enumerate() {
        if index > 0 {
            output.push(b',');
        }
        output.extend_from_slice(operation);
    }
    output.extend_from_slice(b"]}");
    output
}

fn canonical_operation_bytes(definition: &CapabilityOperationDefinition) -> Vec<u8> {
    let mut output = Vec::from(&b"{\"availability\":"[..]);
    output.extend_from_slice(if definition.availability { b"true" } else { b"false" });
    output.extend_from_slice(b",\"effect\":");
    write_json_string(definition.effect.as_str(), &mut output);
    output.extend_from_slice(b",\"help\":");
    match &definition.help {
        Some(help) => write_canonical_json(help, &mut output),
        None => output.extend_from_slice(b"null"),
    }
    output.extend_from_slice(b",\"identity\":");
    write_json_string(&definition.identity, &mut output);
    output.extend_from_slice(b",\"input_schema\":");
    write_canonical_json(&definition.input_schema, &mut output);
    output.extend_from_slice(b",\"name\":");
    write_json_string(&definition.name, &mut output);
    output.extend_from_slice(b",\"output_schema\":");
    write_canonical_json(&definition.output_schema, &mut output);
    output.extend_from_slice(b",\"recipe_bindings\":[");
    let mut bindings = definition.recipe_bindings.iter().collect::<Vec<_>>();
    bindings.sort();
    for (index, binding) in bindings.into_iter().enumerate() {
        if index > 0 {
            output.push(b',');
        }
        write_json_string(binding, &mut output);
    }
    output.extend_from_slice(b"]}");
    output
}
