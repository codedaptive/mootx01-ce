//! `moot_list_lenses` over the provider's own catalog.

use serde_json::{Map, Value};

use super::super::catalog;
use super::super::call::Call;
use super::decode;

/// The lens directory over the provider's own callable names, each row
/// described by the provider's own catalog entry, as Swift projects it.
pub(super) fn run(call: &Call<'_>, arguments: &Map<String, Value>) -> Result<Value, String> {
    let request = decode(arguments, crate::v2::cognition_catalog::CognitionCatalogRequest::decode)?;
    let mut result = crate::surface::execute_cognition_catalog(
        crate::v2::cognition_catalog::CognitionCatalogOperation::Lenses,
        request,
        catalog::tool_names(),
        call.host.registry,
        &call.meta,
    )
    .map_err(|error| error.message)?;
    let rows = result.get_mut("structuredContent")
        .and_then(|structured| structured.get_mut("data"))
        .and_then(|data| data.get_mut("tools"))
        .and_then(Value::as_array_mut);
    for row in rows.into_iter().flatten() {
        let Some(descriptor) = row["name"].as_str().and_then(catalog::descriptor) else { continue };
        let Some(row) = row.as_object_mut() else { continue };
        row.insert("description".to_owned(), Value::String(descriptor.help.description.clone()));
        if row.contains_key("input_schema") {
            row.insert("input_schema".to_owned(), descriptor.input_schema.clone());
            row.insert("output_schema".to_owned(), descriptor.projection.output_schema.clone());
        }
    }
    Ok(result)
}
