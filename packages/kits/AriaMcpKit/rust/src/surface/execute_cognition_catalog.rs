use super::*;

/// One cognition directory over `callable_tool_names`, the caller's own
/// callable operations.
pub(crate) fn execute_cognition_catalog(
    operation: crate::v2::cognition_catalog::CognitionCatalogOperation,
    request: crate::v2::cognition_catalog::CognitionCatalogRequest,
    callable_tool_names: std::collections::BTreeSet<String>,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &crate::v2::render::V2ResultMeta,
) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::cognition_catalog::CognitionCatalogOperation;
    let service = crate::v2::cognition_catalog::CognitionCatalogService::new(
        selected_memory_list_estate_id(registry),
        callable_tool_names,
    );
    let tool = match operation {
        CognitionCatalogOperation::Lenses => crate::v2::cognition_catalog::LIST_LENSES_TOOL,
        CognitionCatalogOperation::Recipes => crate::v2::cognition_catalog::LIST_RECIPES_TOOL,
    };
    // Typed responses carry the data; the text is built from it.
    match operation {
        CognitionCatalogOperation::Lenses => {
            match service.lenses(request) {
                Err(error) => Ok(crate::v2::render::refusal(
                    tool,
                    &crate::v2::render::V2OperationalRefusal {
                        code: error.code.to_owned(),
                        message: error.message.to_owned(),
                        retryable: error.retryable,
                        recovery: None,
                    },
                    meta,
                )),
                Ok(typed) => {
                    let count = typed.tools.len();
                    let data = serde_json::to_value(&typed)
                        .expect("typed cognition lens data must serialize");
                    // Verbose lists the tool names after the count; terse gives
                    // the count and a hint.
                    let text = if request.verbose {
                        let name_list: Vec<&str> = typed.tools.iter()
                            .map(|t| t.name.as_str()).collect();
                        format!(
                            "Listed {} callable cognition tools (full schema). Tools: {}",
                            count,
                            name_list.join(", ")
                        )
                    } else {
                        format!("Listed {} callable cognition tools.", count)
                    };
                    let result = crate::v2::render::success(tool, &data, meta, &text)
                        .map_err(jsonrpc_internal)?;
                    if request.verbose {
                        Ok(result)
                    } else {
                        Ok(crate::v2::render::apply_hint(
                            result, "(terse — pass verbose:true for the full schema row)",
                        ))
                    }
                }
            }
        }
        CognitionCatalogOperation::Recipes => {
            // Read held provider generations only. This must not activate a
            // provider merely because a client browses its capabilities.
            let signals = if request.estate_id.map_or(true, |id| id == selected_memory_list_estate_id(registry)) {
                registry.default.coord.lock().map_err(|_| JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, "selected estate coordinator lock poisoned"))?
                    .signal_capabilities(&registry.default.handle)
                    .map_err(|_| JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, "stored signal capabilities unavailable"))?
            } else { Vec::new() };
            match service.recipes_with_signals(request, signals) {
                Err(error) => Ok(crate::v2::render::refusal(
                    tool,
                    &crate::v2::render::V2OperationalRefusal {
                        code: error.code.to_owned(),
                        message: error.message.to_owned(),
                        retryable: error.retryable,
                        recovery: None,
                    },
                    meta,
                )),
                Ok(typed) => {
                    let count = typed.recipes.len();
                    let data = serde_json::to_value(&typed)
                        .expect("typed cognition recipe data must serialize");
                    // Verbose adds a "<name> requires: <caps>" line for each recipe
                    // with required capabilities; terse gives the count and a hint.
                    let text = if request.verbose {
                        let caps_lines: Vec<String> = typed.recipes.iter()
                            .filter_map(|r| {
                                let caps = r.required_capabilities.as_deref()?;
                                if caps.is_empty() { return None; }
                                Some(format!("{} requires: {}", r.name, caps.join(", ")))
                            })
                            .collect();
                        if caps_lines.is_empty() {
                            format!("Listed {} recipe(s).", count)
                        } else {
                            format!("Listed {} recipe(s).\n{}", count, caps_lines.join("\n"))
                        }
                    } else {
                        format!("Listed {} recipe(s).", count)
                    };
                    let result = crate::v2::render::success(tool, &data, meta, &text)
                        .map_err(jsonrpc_internal)?;
                    if request.verbose {
                        Ok(result)
                    } else {
                        Ok(crate::v2::render::apply_hint(
                            result, "(terse — pass verbose:true for the full schema row)",
                        ))
                    }
                }
            }
        }
    }
}
