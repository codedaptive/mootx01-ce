use super::*;

/// The `METHOD_NOT_FOUND` error for a name the catalog does not admit:
/// `Unknown tool: <name>`, the name capped at 64 scalars plus `…`
/// (`codec::echo`). Both Rust sites raise it: [`SelectedSurface::decode`]
/// and the dispatcher's safety net after it.
pub(crate) fn unknown_tool(name: &str) -> JSONRPCError {
    JSONRPCError::new(
        JSONRPCErrorCode::METHOD_NOT_FOUND,
        format!("Unknown tool: {}", crate::v2::codec::echo(name)),
    )
}
