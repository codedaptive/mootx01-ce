// codechi:test rit
//! The source scan: `dispatch` records the ONNX Runtime path before its command match.

use std::path::Path;

/// The dispatch source, relative to this crate's manifest directory.
const DISPATCH_SOURCE: &str = "src/commands/mod.rs";

/// The declaration of the function that routes every dispatched command.
const DISPATCH_DECLARATION: &str = "pub fn dispatch(";

/// The call that records the process ONNX Runtime path.
const CONFIGURE_CALL: &str = "configure_onnx_runtime_from_settings(";

/// The match in `dispatch` that routes the command to its implementation.
const COMMAND_MATCH: &str = "match command";

/// The text of the function declared by `declaration` in `source`, from the declaration through
/// the brace that closes its body. `declaration` must occur exactly once in `source`, so a second
/// function of the same name fails the scan rather than being picked in its place.
fn function_body<'a>(source: &'a str, declaration: &str) -> &'a str {
    let occurrences = source.matches(declaration).count();
    assert_eq!(occurrences, 1, "`{declaration}` must occur exactly once; found {occurrences}");
    let start = source.find(declaration).expect("declaration found");
    let open = start + source[start..].find('{').expect("function body opens");
    let mut depth = 0usize;
    for (offset, character) in source[open..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &source[start..=open + offset];
                }
            }
            _ => {}
        }
    }
    panic!("body of `{declaration}` does not close");
}

/// The byte offset of `anchor` in `body`. `anchor` must occur exactly once, so a second call site
/// cannot satisfy the order in place of the first.
fn sole_index(body: &str, anchor: &str) -> usize {
    let occurrences = body.matches(anchor).count();
    assert_eq!(occurrences, 1, "`{anchor}` must occur exactly once in dispatch; found {occurrences}");
    body.find(anchor).expect("anchor found")
}

/// R-140 G-1 (a), every command: `dispatch` records the ONNX Runtime path before its command
/// match, so the path is recorded whichever command runs. The behaviour test in `configured_ort_library` drives only
/// `upgrade`, so a call moved into the `upgrade` path still passes it. This scan fails for that
/// move, and for a call placed anywhere below the match.
#[test]
fn dispatch_configures_the_onnx_runtime_before_it_routes_any_command() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DISPATCH_SOURCE);
    let source = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let dispatch = function_body(&source, DISPATCH_DECLARATION);
    let configure = sole_index(dispatch, CONFIGURE_CALL);
    let route = sole_index(dispatch, COMMAND_MATCH);
    assert!(
        configure < route,
        "dispatch must call `{CONFIGURE_CALL}` before `{COMMAND_MATCH}`; found it at byte {configure}, \
         after byte {route}"
    );
}
